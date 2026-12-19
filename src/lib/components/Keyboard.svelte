<script lang="ts">
	import type { LetterState } from '#lib/game.js';

	let {
		keyStates = {} as Record<string, LetterState>,
		previousKeys,
		onKey
	}: {
		keyStates?: Record<string, LetterState>;
		previousKeys?: Record<string, LetterState>;
		onKey: (key: string) => void;
	} = $props();

	// AZERTY layout
	const rows = [
		['A', 'Z', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P'],
		['Q', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L', 'M'],
		['.', 'W', 'X', 'C', 'V', 'B', 'N', 'BACK', 'ENTER']
	];

	const stateLabels: Record<string, string> = {
		correct: 'bien placée',
		misplaced: 'mal placée',
		absent: 'absente'
	};

	function getKeyLabel(key: string): string {
		if (key === 'ENTER') return 'Valider';
		if (key === 'BACK') return 'Effacer';
		if (key === '.') return 'Point';
		const state = keyStates[key];
		if (state && stateLabels[state]) return `${key}, ${stateLabels[state]}`;
		return key;
	}

	function getKeyDisplay(key: string): string {
		if (key === 'ENTER') return '✓';
		if (key === 'BACK') return '⌫';
		return key;
	}

	function getStateClass(key: string): string {
		if (key === 'ENTER' || key === 'BACK' || key === '.') return '';
		const state = keyStates[key];
		if (state) return `key-${state}`;
		return '';
	}
</script>

<div class="keyboard" role="group" aria-label="Clavier" data-testid="keyboard">
	{#each rows as row, i (i)}
		<div class="keyboard-row">
			{#each row as key (key)}
				<button
					class={[
						'key',
						getStateClass(key),
						{
							'key-wide': key === 'ENTER' || key === 'BACK',
							'key-enter': key === 'ENTER',
							'key-changed': previousKeys && keyStates[key] !== previousKeys[key]
						}
					]}
					onclick={(event) => {
						if (event.detail > 0) event.currentTarget.blur();
						onKey(key);
					}}
					aria-label={getKeyLabel(key)}
					data-testid="key-{key}"
					data-key={key}
				>
					{getKeyDisplay(key)}
				</button>
			{/each}
		</div>
	{/each}
</div>

<style>
	.keyboard {
		display: grid;
		gap: clamp(5px, 0.85dvh, 7px);
		width: 100%;
	}
	.keyboard-row {
		display: flex;
		gap: clamp(4px, 0.75vw, 7px);
	}
	.key {
		display: grid;
		place-items: center;
		height: clamp(44px, 6.5dvh, 58px);
		min-width: 0;
		flex: 1;
		font-size: clamp(1rem, 2.1dvh, 1.19rem);
		font-weight: 780;
		background: var(--key);
		border-radius: clamp(7px, 1.8vw, 10px);
		box-shadow:
			0 2px var(--key-edge),
			0 0 0 1px var(--key-border);
	}
	.key-wide,
	[data-key='.'] {
		font-size: clamp(1.25rem, 3dvh, 1.56rem);
	}
	.key-wide {
		flex: 1.55;
	}
	.key-enter,
	.key-correct {
		background: var(--accent);
		color: var(--on-accent);
		box-shadow: 0 2px #1330b9;
	}
	.key-misplaced {
		background: var(--misplaced);
		color: var(--on-misplaced);
		border-radius: 999px;
		box-shadow: 0 2px #d79506;
	}
	.key-absent {
		background: var(--absent);
		color: var(--muted);
	}
	.key-changed {
		animation: key-in 200ms var(--ease-out);
	}
	@keyframes key-in {
		from {
			transform: translateY(3px);
		}
	}
	.key:active {
		transform: translateY(2px);
		box-shadow: none;
	}
</style>
