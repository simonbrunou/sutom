<script lang="ts">
	import { onMount } from 'svelte';

	let {
		onShowRules,
		onShowStats
	}: {
		onShowRules: () => void;
		onShowStats: () => void;
	} = $props();

	let dark = $state(false);
	const label = $derived(dark ? 'Passer au thème clair' : 'Passer au thème sombre');

	let themeColor = $state('');
	function syncTheme() {
		const root = document.documentElement;
		dark = root.dataset.theme
			? root.dataset.theme === 'dark'
			: root.classList.contains('system-dark');
		themeColor = getComputedStyle(root).getPropertyValue('--canvas').trim();
	}

	onMount(() => {
		const system = window.matchMedia?.('(prefers-color-scheme: dark)');
		function syncSystem() {
			document.documentElement.classList.toggle('system-dark', system?.matches ?? false);
			syncTheme();
		}
		syncSystem();
		system?.addEventListener('change', syncSystem);
		return () => system?.removeEventListener('change', syncSystem);
	});

	function toggleTheme() {
		const theme = dark ? 'light' : 'dark';
		document.documentElement.dataset.theme = theme;
		syncTheme();
		try {
			localStorage.setItem('sutom-theme', theme);
		} catch {
			// The choice still applies to this page.
		}
	}
</script>

<svelte:head>
	<meta name="theme-color" content={themeColor} />
</svelte:head>

<header>
	<h1 aria-label="SUTOM">
		<svg viewBox="0 0 196 40" fill="currentColor" aria-hidden="true">
			<g transform="translate(8 2) skewX(-11)">
				<path
					d="M1 24H12C12.3 27 14 28 17.4 28C20.3 28 22 27.1 22 25.5C22 20.8 1.8 24 1.8 11.6C1.8 4 8.3 0 17 0C27.1 0 32.5 4.1 32.6 11.1H22C21.5 8.7 20 8 17.1 8C14.3 8 13 9 13 10.3C13 15.1 33.2 11.5 33.2 24.7C33.2 32.5 26.4 36.3 17.3 36.3C7.2 36.3 1 32.1 1 24Z"
				/>
				<path
					d="M35 1H46V20.6C46 24.5 47.7 27 52.1 27S58.2 24.5 58.2 20.6V1H69V21C69 31 62.5 36.3 52 36.3S35 31 35 21Z"
				/>
				<path d="M71 1H103V10.5H92.5V35.5H81.5V10.5H71Z" />
				<circle cx="120.5" cy="18.2" r="18.2" fill="var(--misplaced)" />
				<circle cx="120.5" cy="18.2" r="7.5" fill="var(--canvas)" />
				<path
					d="M141 35.5V1H155L162 20.2L169 1H183V35.5H172.6V16.8L165.3 35.5H158.7L151.4 16.8V35.5Z"
				/>
			</g>
		</svg>
	</h1>

	<div>
		<button class="theme-toggle" aria-label={label} title={label} onclick={toggleTheme}>
			<svg viewBox="0 0 24 24" aria-hidden="true">
				{#if dark}
					<circle cx="12" cy="12" r="4.3" />
					<path
						d="M12 2v2m0 16v2M2 12h2m16 0h2M4.93 4.93l1.42 1.42m11.3 11.3 1.42 1.42M4.93 19.07l1.42-1.42m11.3-11.3 1.42-1.42"
					/>
				{:else}
					<path
						stroke-linejoin="round"
						d="M20.9 13.8A9.1 9.1 0 0 1 10.2 3.1a9 9 0 1 0 10.7 10.7Z"
					/>
				{/if}
			</svg>
		</button>

		<button aria-label="Statistiques" onclick={onShowStats}>
			<svg viewBox="0 0 24 24" aria-hidden="true">
				<path stroke-width="2.8" d="M5 19v-7M12 19V4M19 19V9" />
			</svg>
		</button>

		<button aria-label="Règles du jeu" onclick={onShowRules}>
			<svg viewBox="0 0 24 24" aria-hidden="true">
				<circle cx="12" cy="12" r="9.25" /><path
					d="M9.3 9a2.78 2.78 0 1 1 4.25 2.36Q12 12.2 12 13.5M12 16.8h.01"
				/>
			</svg>
		</button>
	</div>
</header>

<style>
	header,
	div {
		display: flex;
		align-items: center;
	}
	header {
		justify-content: space-between;
		padding: 0 6px;
	}
	h1 {
		color: var(--highlight);
		line-height: 0;
		width: min(49%, clamp(148px, 20dvh, 190px));
	}
	h1 svg {
		width: 100%;
	}
	div {
		gap: 8px;
	}
	button {
		display: grid;
		place-items: center;
		width: clamp(40px, 5dvh, 42px);
		aspect-ratio: 1;
		border-radius: 50%;
		background: var(--tool);
		color: var(--tool-text);
	}
	.theme-toggle {
		color: var(--theme-icon);
	}
	button svg {
		width: 23px;
		fill: none;
		stroke: currentColor;
		stroke-width: 2;
		stroke-linecap: round;
	}
</style>
