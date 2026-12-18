<script lang="ts">
	import type { TileData } from '#lib/game.js';
	import Row from './Row.svelte';

	let {
		grid,
		currentRowIndex = 0,
		shakeRow = -1,
		revealRow = -1
	}: {
		grid: TileData[][];
		currentRowIndex?: number;
		shakeRow?: number;
		revealRow?: number;
	} = $props();
</script>

<div
	class="board"
	role="grid"
	aria-label="Grille de jeu"
	data-testid="board"
	id="game"
	tabindex="-1"
>
	{#each grid as row, i (i)}
		<Row
			tiles={row}
			animate={i === revealRow}
			shake={i === shakeRow}
			rowLabel="Essai {i + 1}"
			active={i === currentRowIndex && row[0]?.state === 'tbd'}
		/>
	{/each}
</div>

<style>
	.board {
		display: grid;
		justify-content: center;
		gap: var(--tile-gap);
	}
</style>
