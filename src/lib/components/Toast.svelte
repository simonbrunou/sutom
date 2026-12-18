<script lang="ts">
	let {
		message = '',
		visible = false,
		variant = 'default' as 'default' | 'success' | 'error' | 'info'
	}: {
		message?: string;
		visible?: boolean;
		variant?: 'default' | 'success' | 'error' | 'info';
	} = $props();
</script>

<div
	class={[`toast toast-${variant}`, { 'toast-hidden': !visible || !message }]}
	role="status"
	aria-live="polite"
	aria-atomic="true"
	data-testid="toast"
>
	<span class="toast-text">{visible && message ? message : ''}</span>
</div>

<style>
	.toast {
		position: fixed;
		top: max(14px, env(safe-area-inset-top));
		left: 50%;
		transform: translateX(-50%);
		width: max-content;
		max-width: calc(100vw - 24px);
		padding: 12px 20px;
		border-radius: 14px;
		background: var(--ink);
		color: var(--paper);
		font-weight: 700;
		font-size: 0.95rem;
		text-align: center;
		z-index: 200;
		pointer-events: none;
		box-shadow: 0 6px 24px #0e132128;
	}
	.toast:not(.toast-hidden) {
		animation: slide-down 0.22s var(--ease-out);
	}
	.toast-hidden {
		padding: 0;
		box-shadow: none;
	}
	.toast-success {
		background: var(--accent);
		color: white;
	}
	.toast-error {
		background: var(--error);
		color: var(--paper);
	}
	.toast-info {
		background: var(--near);
		color: #24202a;
	}
</style>
