<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { MediaQuery } from 'svelte/reactivity';
	import {
		createInitialState,
		addLetter,
		removeLetter,
		submitGuess,
		getGridData,
		getKeyboardState,
		getDailyWord,
		getDayIndex,
		type GameState
	} from '#lib/game.js';
	import { ANSWER_WORDS, loadValidGuesses } from '#lib/words.js';
	import { loadStats, saveStats, recordResult, winPercent } from '#lib/stats.js';
	import Header from '#lib/components/Header.svelte';
	import Board from '#lib/components/Board.svelte';
	import Keyboard from '#lib/components/Keyboard.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import Toast from '#lib/components/Toast.svelte';

	let gameState: GameState = $state(createInitialState(getDailyWord(ANSWER_WORDS)));
	// Persistent play stats. Safe at init: loadStats() returns empty stats when
	// localStorage is absent (prerender), then reads the real values on the client.
	let stats = $state(loadStats());
	let shakeRow = $state(-1);
	const revealStagger = 105;
	const revealDuration = 400;
	const reducedMotion = new MediaQuery('prefers-reduced-motion: reduce');
	let animateTiles = $state(false);
	const motionEnabled = $derived(!reducedMotion.current || animateTiles);
	let beforeReveal = $state<GameState>();
	let revealTimeout: ReturnType<typeof setTimeout> | undefined;
	let toastMessage = $state('');
	let toastVisible = $state(false);
	let toastVariant = $state<'default' | 'success' | 'error' | 'info'>('default');
	let showRules = $state(false);
	let showStats = $state(false);
	let showConfetti = $state(false);
	let countdown = $state('');
	let toastTimeout: ReturnType<typeof setTimeout> | undefined;
	let statsTimeout: ReturnType<typeof setTimeout> | undefined;
	let countdownInterval: ReturnType<typeof setInterval> | undefined;
	// True while Enter waits for the valid-guesses list. handleKey ignores every
	// key until the guess on the row has been checked.
	let checkingGuess = false;

	// Save immediately, but keep the previous keyboard and hints during the reveal.
	const visible = $derived(beforeReveal ?? gameState);
	const revealRow = $derived(beforeReveal ? beforeReveal.guesses.length : -1);
	const grid = $derived.by(() => {
		const rows = getGridData(visible);
		if (beforeReveal) rows[revealRow] = getGridData(gameState)[revealRow];
		return rows;
	});
	const keyStates = $derived(getKeyboardState(visible.guesses, visible.solution));
	const currentRowIndex = $derived(gameState.guesses.length);
	const dayFormat = new Intl.DateTimeFormat('fr-FR', {
		weekday: 'long',
		day: 'numeric',
		month: 'long'
	});
	let dayLabel = $state(dayFormat.format(new Date()));
	// Stats histogram: tallest bucket scales the bars; today's winning row is highlighted.
	const distributionMax = $derived(Math.max(1, ...stats.distribution));
	const todayAttempt = $derived(gameState.gameStatus === 'won' ? gameState.guesses.length : -1);
	const pageTitle = $derived(
		visible.gameStatus === 'won'
			? 'Gagné !'
			: visible.gameStatus === 'lost'
				? 'Perdu'
				: `Essai ${visible.guesses.length + 1} / ${visible.maxAttempts}`
	);

	// Precomputed confetti bits so we don't re-randomize on each render
	const confettiPieces = Array.from({ length: 60 }, (_, i) => ({
		left: Math.random() * 100,
		delay: Math.random() * 0.6,
		duration: 2.2 + Math.random() * 1.6,
		color: ['var(--accent)', 'var(--highlight)', 'var(--misplaced)'][i % 3],
		size: 6 + Math.floor(Math.random() * 6),
		rotate: Math.floor(Math.random() * 360)
	}));

	function haptic(pattern: number | number[]) {
		try {
			if (typeof navigator !== 'undefined' && 'vibrate' in navigator) {
				navigator.vibrate(pattern);
			}
		} catch {
			// ignore
		}
	}

	function showToast(msg: string, duration = 2000, variant: typeof toastVariant = 'default') {
		if (toastTimeout) clearTimeout(toastTimeout);
		toastMessage = msg;
		toastVariant = variant;
		toastVisible = true;
		toastTimeout = setTimeout(() => {
			toastVisible = false;
		}, duration);
	}

	function openStats() {
		finishReveal();
		clearTimeout(statsTimeout);
		showStats = true;
	}

	function finishReveal() {
		clearTimeout(revealTimeout);
		beforeReveal = undefined;
	}

	function formatDateFR(date: Date): string {
		return date.toLocaleDateString('fr-FR', { day: 'numeric', month: 'long', year: 'numeric' });
	}

	function buildShareText(): string {
		const attemptStr =
			gameState.gameStatus === 'won'
				? `${gameState.guesses.length}/${gameState.maxAttempts}`
				: `X/${gameState.maxAttempts}`;
		const dateStr = formatDateFR(new Date());
		return `SUTOM - ${dateStr}\n${attemptStr}\n\n${emojiGrid.join('\n')}`;
	}

	const emojiGrid = $derived(
		grid
			.slice(0, currentRowIndex)
			.map((row) =>
				row
					.map((t) => (t.state === 'correct' ? '🟦' : t.state === 'misplaced' ? '🟡' : '⬛'))
					.join('')
			)
	);

	async function shareResult() {
		const text = buildShareText();
		if (typeof navigator !== 'undefined' && navigator.share) {
			try {
				await navigator.share({ text });
				return;
			} catch (err) {
				if (err instanceof Error && err.name === 'AbortError') return;
			}
		}
		if (typeof navigator !== 'undefined' && navigator.clipboard?.writeText) {
			try {
				await navigator.clipboard.writeText(text);
				showToast('Copié dans le presse-papier', 2000, 'success');
				return;
			} catch {
				// fall through
			}
		}
		window.prompt('Copiez ce texte :', text);
	}

	function updateCountdown() {
		const now = new Date();
		dayLabel = dayFormat.format(now);
		const tomorrow = new Date(now);
		tomorrow.setDate(tomorrow.getDate() + 1);
		tomorrow.setHours(0, 0, 0, 0);
		const diff = tomorrow.getTime() - now.getTime();
		const h = Math.floor(diff / 3_600_000);
		const m = Math.floor((diff % 3_600_000) / 60_000);
		const s = Math.floor((diff % 60_000) / 1000);
		countdown = `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;

		const todayWord = getDailyWord(ANSWER_WORDS);
		if (todayWord !== gameState.solution) {
			finishReveal();
			gameState = createInitialState(todayWord);
		}
	}

	function triggerConfetti() {
		showConfetti = true;
		setTimeout(() => (showConfetti = false), 4200);
	}

	// Checks the guess on the row against the valid-guesses list, waiting for the
	// list when it has not loaded yet, then submits it or rejects it.
	async function checkAndSubmitGuess() {
		const { solution, currentGuess: guess } = gameState;
		let validGuesses: Set<string>;
		checkingGuess = true;
		try {
			validGuesses = await loadValidGuesses();
		} catch {
			showToast('Dictionnaire indisponible, rechargez la page', 4000, 'error');
			return;
		} finally {
			checkingGuess = false;
		}
		// A midnight rollover in updateCountdown may have replaced the game while
		// the list loaded; the guess belongs to yesterday's word, so drop it.
		if (gameState.solution !== solution || gameState.currentGuess !== guess) return;

		if (!validGuesses.has(guess.toUpperCase())) {
			showToast('Mot non reconnu', 1800, 'error');
			shakeRow = currentRowIndex;
			haptic([30, 40, 30]);
			setTimeout(() => (shakeRow = -1), 600);
			return;
		}
		// The first letter is given, so staggering starts at the second letter.
		const animDelay = motionEnabled ? (solution.length - 2) * revealStagger + revealDuration : 0;
		if (animDelay) {
			beforeReveal = gameState;
			revealTimeout = setTimeout(finishReveal, animDelay);
		}
		gameState = submitGuess(gameState);

		if (gameState.gameStatus === 'playing') {
			haptic(15);
			return;
		}

		const won = gameState.gameStatus === 'won';
		const messages = [
			'Génial !',
			'Magnifique !',
			'Superbe !',
			'Bien joué !',
			'De justesse !',
			'Ouf !'
		];
		const message = won
			? (messages[gameState.guesses.length - 1] ?? 'Bravo !')
			: `Le mot était : ${solution}`;
		setTimeout(() => {
			if (gameState.solution !== solution) return;
			if (!showRules && !showStats) showToast(message, 1800, won ? 'success' : 'error');
			if (won) triggerConfetti();
			haptic(won ? [40, 50, 40, 50, 80] : [100, 50, 100]);
		}, animDelay);
		statsTimeout = setTimeout(() => {
			if (!showRules && gameState.solution === solution && gameState.gameStatus !== 'playing')
				showStats = true;
		}, animDelay + 2000);
	}

	function handleKey(key: string) {
		if (gameState.gameStatus !== 'playing' || checkingGuess) return;
		if (beforeReveal) finishReveal();

		if (key === 'ENTER') {
			if (gameState.currentGuess.length < gameState.solution.length) {
				showToast('Pas assez de lettres', 1800, 'info');
				shakeRow = currentRowIndex;
				haptic(40);
				setTimeout(() => (shakeRow = -1), 600);
				return;
			}
			void checkAndSubmitGuess();
			return;
		}

		if (key === 'BACK') {
			gameState = removeLetter(gameState);
			haptic(8);
			return;
		}

		if (/^[A-Z]$/.test(key) || key === '.') {
			gameState = addLetter(gameState, key);
			haptic(5);
		}
	}

	function handleKeydown(e: KeyboardEvent) {
		if (showRules || showStats || e.defaultPrevented || e.isComposing) return;
		if (e.ctrlKey || e.metaKey || e.altKey) return;

		const key = e.key.toUpperCase();
		if (e.target instanceof HTMLButtonElement) {
			if (key === 'ENTER') return;
			if (/^[A-Z.]$/.test(key) || key === 'BACKSPACE') e.target.blur();
		}

		if (key === 'ENTER') {
			e.preventDefault();
			handleKey('ENTER');
		} else if (key === 'BACKSPACE') {
			e.preventDefault();
			handleKey('BACK');
		} else if (/^[A-Z]$/.test(key)) {
			e.preventDefault();
			handleKey(key);
		} else if (e.key === '.') {
			e.preventDefault();
			handleKey('.');
		}
	}

	onMount(() => {
		try {
			const saved = localStorage.getItem('sutom-state');
			if (saved) {
				const parsed = JSON.parse(saved);
				const todayWord = getDailyWord(ANSWER_WORDS);
				// Only trust a save that is today's word AND has the expected shape, so a
				// corrupted/tampered entry can't inject malformed guesses into the board.
				if (
					parsed?.solution === todayWord &&
					Array.isArray(parsed.guesses) &&
					parsed.guesses.every((g: unknown) => typeof g === 'string') &&
					typeof parsed.currentGuess === 'string' &&
					(parsed.gameStatus === 'playing' ||
						parsed.gameStatus === 'won' ||
						parsed.gameStatus === 'lost') &&
					typeof parsed.maxAttempts === 'number'
				) {
					gameState = parsed;
				}
			}
		} catch {
			// Ignore parse errors
		}
		// Start loading the valid-guesses list now that the grid is on screen. A
		// failed load is not cached, and Enter reports it and loads again.
		loadValidGuesses().catch(() => {});
		updateCountdown();
		countdownInterval = setInterval(updateCountdown, 1000);
	});

	onDestroy(() => {
		clearTimeout(revealTimeout);
		clearTimeout(statsTimeout);
		if (countdownInterval) clearInterval(countdownInterval);
		if (toastTimeout) clearTimeout(toastTimeout);
	});

	$effect(() => {
		try {
			localStorage.setItem('sutom-state', JSON.stringify(gameState));
		} catch {
			// Ignore storage errors
		}
	});

	// Fold each finished game into the persistent stats exactly once. recordResult is
	// idempotent by day and returns the same reference on a no-op, so this settles
	// after the first record instead of looping.
	$effect(() => {
		if (gameState.gameStatus === 'playing') return;
		const next = recordResult(stats, {
			dayIndex: getDayIndex(),
			won: gameState.gameStatus === 'won',
			attempts: gameState.guesses.length
		});
		if (next !== stats) {
			stats = next;
			saveStats(next);
		}
	});
</script>

<svelte:head>
	<title>{pageTitle} - SUTOM</title>
</svelte:head>

<svelte:window onkeydown={handleKeydown} />

<div
	class="game-container"
	data-animate-tiles={animateTiles ? '' : undefined}
	style:--letters={gameState.solution.length}
	style:--reveal-stagger="{revealStagger}ms"
	style:--reveal-duration="{revealDuration}ms"
>
	<Header onShowRules={() => (showRules = true)} onShowStats={openStats} />
	<main>
		<div class="board-container">
			<div class="meta">
				<span>
					<svg viewBox="0 0 24 24" aria-hidden="true">
						<rect x="3" y="5" width="18" height="16" rx="4" />
						<path d="M7.5 3v4M16.5 3v4M3 10h18" />
					</svg>
					<time>{dayLabel}</time>
				</span>
				<span aria-live="polite">
					{pageTitle}
					<span class="progress" aria-hidden="true">
						{#each grid as _, i (i)}
							<i
								class={{
									done: i < visible.guesses.length,
									next: visible.gameStatus === 'playing' && i === visible.guesses.length
								}}
							></i>
						{/each}
					</span>
				</span>
			</div>
			<Board {grid} currentRowIndex={visible.guesses.length} {shakeRow} {revealRow} />
		</div>
		{#if visible.gameStatus === 'playing'}
			<Keyboard {keyStates} onKey={handleKey} />
		{:else}
			<div class="end">
				<strong>
					{#if gameState.gameStatus === 'won'}
						{gameState.solution} en {currentRowIndex} essai{currentRowIndex > 1 ? 's' : ''}
					{:else}
						Le mot du jour était {gameState.solution}
					{/if}
				</strong>
				<span>Prochain mot dans {countdown}</span>
				<button class="share-btn" onclick={openStats}>Voir mes statistiques</button>
				<button class="share-link" onclick={shareResult}>Partager mon résultat</button>
			</div>
		{/if}
	</main>

	{#if showConfetti}
		<div class="confetti" aria-hidden="true">
			{#each confettiPieces as p, i (i)}
				<span
					class="confetti-piece"
					style="left:{p.left}%; background:{p.color}; width:{p.size}px; animation-delay:{p.delay}s; animation-duration:{p.duration}s; transform:rotate({p.rotate}deg);"
					style:height="{p.size * 1.6}px"
				></span>
			{/each}
		</div>
	{/if}

	<Toast message={toastMessage} visible={toastVisible} variant={toastVariant} />

	<Modal open={showRules} title="Comment jouer" onClose={() => (showRules = false)}>
		<div class="rules">
			<p>Trouvez le mot du jour en <strong>6 essais</strong>.</p>
			<p>
				La <strong>première lettre</strong> vous est offerte. Chaque essai doit être un mot valide.
			</p>

			<div class="rules-section" role="list" aria-label="Indices">
				<div class="rule-example" role="listitem">
					<div class="example-tile correct" aria-hidden="true">O</div>
					<span>Lettre bien placée</span>
				</div>
				<div class="rule-example" role="listitem">
					<div class="example-tile misplaced" aria-hidden="true">A</div>
					<span>Lettre présente mais mal placée</span>
				</div>
				<div class="rule-example" role="listitem">
					<div class="example-tile absent" aria-hidden="true">X</div>
					<span>Lettre absente du mot</span>
				</div>
			</div>

			<p>
				Les lettres bien placées servent d’indices à l’essai suivant. Retapez-les, sauf la première.
			</p>
			<p>Le point sert de repère temporaire. Effacez-le avant de valider.</p>
			{#if reducedMotion.current}
				<label class="motion-option">
					<input type="checkbox" bind:checked={animateTiles} />
					Animer les lettres jusqu’au rechargement
				</label>
			{/if}
			<p class="rules-note">Un nouveau mot vous attend chaque jour à minuit.</p>
		</div>
	</Modal>

	<Modal open={showStats} title="Statistiques" onClose={() => (showStats = false)}>
		<div class="stats">
			{#if gameState.gameStatus !== 'playing'}
				<div class="stats-headline">
					{#if gameState.gameStatus === 'won'}
						<div>
							<div class="stats-title">Bravo !</div>
							<div class="stats-subtitle">
								Trouvé en {gameState.guesses.length} essai{gameState.guesses.length > 1 ? 's' : ''}
							</div>
						</div>
					{:else}
						<div>
							<div class="stats-title">Le mot était</div>
							<div class="stats-word">{gameState.solution}</div>
						</div>
					{/if}
				</div>
			{/if}

			<div class="stats-grid">
				<div class="stat">
					<span class="stat-value">{gameState.guesses.length}</span>
					<span class="stat-label">Essais</span>
				</div>
				<div class="stat">
					<span class="stat-value">{gameState.solution.length}</span>
					<span class="stat-label">Lettres</span>
				</div>
				<div class="stat">
					<span class="stat-value stat-result">
						{#if gameState.gameStatus === 'won'}
							<span class="result-pill result-win">Gagné</span>
						{:else if gameState.gameStatus === 'lost'}
							<span class="result-pill result-loss">Perdu</span>
						{:else}
							<span class="result-pill result-playing">En cours</span>
						{/if}
					</span>
					<span class="stat-label">Résultat</span>
				</div>
			</div>

			{#if emojiGrid.length > 0}
				<div class="emoji-grid" role="img" aria-label="Résumé de la partie">
					{#each emojiGrid as line, i (i)}
						<div class="emoji-line">{line}</div>
					{/each}
				</div>
			{/if}

			<div class="lifetime">
				<div class="lifetime-stats">
					<div class="lifetime-stat">
						<span class="lifetime-stat-value">{stats.played}</span>
						<span class="lifetime-stat-label">Parties</span>
					</div>
					<div class="lifetime-stat">
						<span class="lifetime-stat-value">{winPercent(stats)}</span>
						<span class="lifetime-stat-label">% vict.</span>
					</div>
					<div class="lifetime-stat">
						<span class="lifetime-stat-value">{stats.currentStreak}</span>
						<span class="lifetime-stat-label">Série</span>
					</div>
					<div class="lifetime-stat">
						<span class="lifetime-stat-value">{stats.maxStreak}</span>
						<span class="lifetime-stat-label">Record</span>
					</div>
				</div>

				{#if stats.played > 0}
					<div class="dist">
						<div class="dist-title">Répartition des essais</div>
						{#each stats.distribution as count, i (i)}
							<div class="dist-row">
								<span class="dist-index">{i + 1}</span>
								<div class="dist-bar-track">
									<div
										class={['dist-bar', { 'dist-bar-today': todayAttempt === i + 1 }]}
										style="width: {count === 0 ? 0 : Math.round((count / distributionMax) * 100)}%"
									>
										<span class="dist-count">{count}</span>
									</div>
								</div>
							</div>
						{/each}
					</div>
				{/if}
			</div>

			<div class="countdown">
				<span class="countdown-label">Prochain mot dans</span>
				<span class="countdown-value">{countdown}</span>
			</div>

			{#if gameState.gameStatus !== 'playing'}
				<button class="share-btn" onclick={shareResult}>
					<svg
						width="18"
						height="18"
						viewBox="0 0 24 24"
						fill="none"
						stroke="currentColor"
						stroke-width="2.2"
						stroke-linecap="round"
						stroke-linejoin="round"
						aria-hidden="true"
					>
						<circle cx="18" cy="5" r="3" />
						<circle cx="6" cy="12" r="3" />
						<circle cx="18" cy="19" r="3" />
						<line x1="8.59" y1="13.51" x2="15.42" y2="17.49" />
						<line x1="15.41" y1="6.51" x2="8.59" y2="10.49" />
					</svg>
					Partager
				</button>
			{/if}
		</div>
	</Modal>
</div>

<style>
	.game-container {
		--tile-gap: clamp(5px, 0.9dvh, 9px);
		--tile-size: min(
			68px,
			7.15dvh,
			calc((min(100vw, 592px) - 32px + var(--tile-gap)) / var(--letters) - var(--tile-gap))
		);
		display: flex;
		flex-direction: column;
		justify-content: center;
		width: min(100%, 576px);
		min-height: 100dvh;
		margin: auto;
		padding: max(12px, env(safe-area-inset-top)) 8px max(16px, env(safe-area-inset-bottom));
		gap: clamp(22px, 6dvh, 70px);
	}
	main {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: clamp(22px, 4dvh, 48px);
	}
	.board-container {
		min-width: min(100%, 360px);
	}
	.meta,
	.meta span {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.meta {
		justify-content: space-between;
		margin-bottom: clamp(12px, 2dvh, 22px);
		font-size: 14px;
		font-weight: 650;
	}
	time::first-letter {
		text-transform: uppercase;
	}
	.meta svg {
		width: 18px;
		stroke: var(--highlight);
		fill: none;
		stroke-width: 2;
		stroke-linecap: round;
	}
	.meta .progress {
		gap: 4px;
		margin-left: 3px;
	}
	.progress i {
		width: 9px;
		height: 12px;
		border-radius: 2px;
		transform: skewX(-11deg);
		background: var(--progress);
	}
	.progress .done {
		background: var(--highlight);
	}
	.progress .next {
		background: var(--misplaced);
	}
	.end {
		display: grid;
		gap: 12px;
		justify-items: center;
		align-content: center;
		min-height: clamp(144px, 21dvh, 188px);
		text-align: center;
		font-variant-numeric: tabular-nums;
	}
	.share-link {
		font-weight: 750;
		color: var(--highlight);
		text-decoration: underline;
		text-underline-offset: 3px;
		padding: 5px;
	}
	.end strong {
		font-size: 1.25rem;
	}
	@media (max-width: 600px) {
		.game-container {
			--tile-gap: 6px;
		}
	}
	@media (max-width: 420px) {
		.board-container {
			min-width: calc(100% - 12px);
		}
		.meta {
			font-size: 13px;
		}
	}
	@media (max-width: 370px) {
		.meta .progress {
			display: none;
		}
	}
	@media (max-height: 740px) {
		.game-container {
			--tile-gap: 5px;
			--tile-size: min(max(32px, 6.35dvh), calc((100vw - 26px) / var(--letters) - 5px));
			gap: 3.6dvh;
		}
		main {
			gap: 2.4dvh;
		}
		.meta {
			margin-bottom: 10px;
		}
	}

	.confetti {
		position: fixed;
		inset: 0;
		pointer-events: none;
		overflow: hidden;
	}
	.confetti-piece {
		position: absolute;
		top: -20px;
		animation: confetti-fall linear both;
		border-radius: 2px;
	}
	@media (prefers-reduced-motion: reduce) {
		.confetti {
			display: none;
		}
	}
	.rules,
	.stats {
		display: grid;
		gap: 16px;
	}
	.rules {
		line-height: 1.5;
	}
	.motion-option {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 44px;
		cursor: pointer;
	}
	.motion-option input {
		width: 20px;
		height: 20px;
		flex: none;
		accent-color: var(--accent);
	}
	.rules-section {
		display: grid;
		gap: 10px;
	}
	.rule-example {
		display: flex;
		align-items: center;
		gap: 12px;
	}
	.example-tile {
		display: grid;
		place-items: center;
		flex: none;
		width: 38px;
		aspect-ratio: 1;
		font-size: 1.25rem;
		font-weight: 850;
		border-radius: 12%;
	}
	.correct {
		background: var(--accent);
		color: var(--on-accent);
	}
	.misplaced {
		background: var(--misplaced);
		color: var(--on-misplaced);
		border-radius: 50%;
	}
	.absent {
		background: var(--absent);
		color: var(--muted);
	}
	.rules-note,
	.countdown {
		border-top: 1px solid var(--line);
		padding-top: 16px;
		color: var(--muted);
	}
	.stats {
		text-align: center;
		font-variant-numeric: tabular-nums;
	}
	.stats-headline {
		background: var(--blank);
		border-radius: 12px;
		padding: 12px;
	}
	.stats-title,
	.stats-word {
		font-weight: 850;
		font-size: 1.25rem;
		color: var(--highlight);
	}
	.stats-grid,
	.lifetime-stats {
		display: flex;
		align-items: stretch;
	}
	.stat,
	.lifetime-stat {
		display: flex;
		flex-direction: column;
		flex: 1;
		align-items: center;
	}
	.stat-value,
	.lifetime-stat-value {
		font-weight: 800;
		font-size: 1.5rem;
	}
	.stat-label,
	.lifetime-stat-label {
		font-size: 0.84rem;
		color: var(--muted);
	}
	.stat-result {
		display: grid;
		place-items: center;
		flex: 1;
	}
	.result-pill {
		background: var(--absent);
		border-radius: 8px;
		padding: 4px 8px;
		font-size: 0.875rem;
	}
	.result-win,
	.dist-bar-today {
		color: var(--on-accent);
		background: var(--accent);
	}
	.result-loss {
		color: var(--error);
		background: var(--blank);
	}
	.emoji-grid {
		line-height: 1.22;
	}
	.lifetime {
		border-top: 1px solid var(--line);
		padding-top: 16px;
	}
	.dist-title {
		margin: 16px 0 8px;
		text-align: left;
		font-weight: 750;
	}
	.dist-row {
		display: flex;
		align-items: center;
		gap: 8px;
		margin-top: 4px;
		font-size: 0.85rem;
		font-weight: 700;
	}
	.dist-index {
		width: 1em;
	}
	.dist-bar-track {
		flex: 1;
	}
	.dist-bar {
		width: max-content;
		min-width: 2em;
		padding: 2px 8px;
		border-radius: 5px;
		text-align: right;
	}
	.dist-bar:not(.dist-bar-today) {
		background: var(--absent);
	}
	.countdown {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		flex-wrap: wrap;
	}
	.countdown-value {
		color: var(--ink);
		font-weight: 800;
		font-size: 1.15rem;
	}
	.share-btn {
		display: flex;
		gap: 10px;
		justify-content: center;
		align-items: center;
		border-radius: 12px;
		font-weight: 750;
		min-height: 46px;
		padding: 10px 24px;
		background: var(--accent);
		color: var(--on-accent);
	}
</style>
