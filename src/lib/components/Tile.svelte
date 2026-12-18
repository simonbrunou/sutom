<script lang="ts">
	import type { LetterState } from '#lib/game.js';

	let {
		letter = '',
		state = 'empty' as LetterState,
		index = 0,
		animate = false,
		active = false,
		cursor = false,
		initial = false,
		placeholder = false
	}: {
		letter?: string;
		state?: LetterState;
		index?: number;
		animate?: boolean;
		active?: boolean;
		cursor?: boolean;
		initial?: boolean;
		placeholder?: boolean;
	} = $props();

	function getAriaLabel(): string {
		if (initial) return `${letter}, lettre donnée`;
		if (placeholder) return `${letter}, indice`;
		if (!letter) return 'Vide';
		const stateLabels: Record<LetterState, string> = {
			correct: 'bien placée',
			misplaced: 'mal placée',
			absent: 'absente',
			empty: '',
			tbd: 'en attente'
		};
		return `${letter}, ${stateLabels[state] || 'en attente'}`;
	}
</script>

<div
	class={['tile', { active, cursor, animate }]}
	style:--index={index}
	role="gridcell"
	aria-label={getAriaLabel()}
	aria-roledescription="lettre"
	data-testid="tile"
	data-state={initial ? 'initial' : placeholder ? 'placeholder' : state}
>
	{letter}
</div>

<style>
	.tile {
		display: grid;
		place-items: center;
		width: var(--tile-size);
		height: var(--tile-size);
		border-radius: 12%;
		font-size: calc(var(--tile-size) * 0.52);
		font-weight: 860;
		letter-spacing: -0.025em;
		line-height: 1;
		text-transform: uppercase;
		user-select: none;
	}
	[data-state='empty']:not(.active) {
		background: var(--blank);
	}
	[data-state='empty']:not(.active)::before {
		content: '';
		width: 8%;
		aspect-ratio: 1;
		border-radius: 50%;
		background: var(--dot);
	}
	.active {
		background: var(--paper);
		box-shadow: inset 0 0 0 1.5px var(--outline);
	}
	[data-state='placeholder'] {
		color: var(--hint);
		font-weight: 550;
	}
	.cursor {
		box-shadow:
			inset 0 0 0 2px var(--highlight),
			0 3px var(--highlight);
		transform: translateY(-2px);
	}
	[data-state='initial'],
	[data-state='correct'] {
		background: var(--accent);
		color: var(--on-accent);
		box-shadow: none;
	}
	[data-state='misplaced'] {
		background: var(--misplaced);
		color: var(--on-misplaced);
		border-radius: 50%;
	}
	[data-state='absent'] {
		background: var(--absent);
		color: var(--muted);
	}
	[data-state='tbd'] {
		animation: press-letter 0.14s ease-out;
	}
	.animate {
		animation: settle var(--reveal-duration) ease-out calc(var(--index) * var(--reveal-stagger))
			backwards;
	}
	@keyframes press-letter {
		from {
			transform: translateY(-2px);
			box-shadow: 0 3px var(--highlight);
		}
	}
	@keyframes settle {
		from {
			transform: scale(0.93);
			background: var(--paper);
			color: var(--ink);
		}
	}
</style>
