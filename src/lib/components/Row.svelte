<script lang="ts">
	import type { TileData } from '#lib/game.js';
	import Tile from './Tile.svelte';
	let {
		tiles,
		active,
		animate,
		shake,
		rowLabel
	}: {
		tiles: TileData[];
		active: boolean;
		animate: boolean;
		shake: boolean;
		rowLabel: string;
	} = $props();
	const cursor = $derived(active ? tiles.findIndex((tile) => tile.state === 'empty') : -1);
</script>

<div class={['row', { shake }]} role="row" aria-label={rowLabel} data-testid="row">
	{#each tiles as tile, i (i)}
		<Tile
			letter={tile.placeholder && !active ? '' : tile.letter}
			state={tile.state}
			index={i}
			{animate}
			{active}
			initial={active && i === 0}
			cursor={i === cursor}
			placeholder={active && tile.placeholder}
		/>
	{/each}
</div>

<style>
	.row {
		display: flex;
		gap: var(--tile-gap);
	}
	.shake {
		animation: shake 0.5s ease;
	}
</style>
