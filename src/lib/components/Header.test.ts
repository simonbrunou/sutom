import { tick } from 'svelte';
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/svelte';
import Header from './Header.svelte';

describe('Header', () => {
	afterEach(() => {
		delete document.documentElement.dataset.theme;
		document.documentElement.classList.remove('system-dark');
		localStorage.removeItem('sutom-theme');
		vi.restoreAllMocks();
		vi.unstubAllGlobals();
	});

	it('uses the system theme until the player chooses a theme', async () => {
		const system = Object.assign(new EventTarget(), { matches: false });
		vi.stubGlobal('matchMedia', () => system);
		render(Header, { props: { onShowRules: vi.fn(), onShowStats: vi.fn() } });
		system.matches = true;
		system.dispatchEvent(new Event('change'));
		await tick();
		expect(localStorage.getItem('sutom-theme')).toBeNull();
		await fireEvent.click(screen.getByLabelText('Passer au thème clair'));
		expect(document.documentElement.dataset.theme).toBe('light');
		expect(localStorage.getItem('sutom-theme')).toBe('light');
		system.dispatchEvent(new Event('change'));
		await tick();
		await fireEvent.click(screen.getByLabelText('Passer au thème sombre'));
		expect(document.documentElement.dataset.theme).toBe('dark');
		expect(localStorage.getItem('sutom-theme')).toBe('dark');
	});

	it('applies the selected theme when storage writes fail', async () => {
		document.documentElement.dataset.theme = 'dark';
		vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
			throw new Error('unavailable');
		});
		render(Header, { props: { onShowRules: vi.fn(), onShowStats: vi.fn() } });
		await fireEvent.click(screen.getByLabelText('Passer au thème clair'));
		expect(document.documentElement.dataset.theme).toBe('light');
		expect(screen.getByLabelText('Passer au thème sombre')).toBeVisible();
	});

	it('renders the title SUTOM', () => {
		render(Header, { props: { onShowRules: vi.fn(), onShowStats: vi.fn() } });
		expect(screen.getByRole('heading', { name: 'SUTOM' })).toBeVisible();
	});

	it('renders rules button with aria-label', () => {
		render(Header, { props: { onShowRules: vi.fn(), onShowStats: vi.fn() } });
		const rulesBtn = screen.getByLabelText('Règles du jeu');
		expect(rulesBtn).toBeInTheDocument();
	});

	it('renders stats button with aria-label', () => {
		render(Header, { props: { onShowRules: vi.fn(), onShowStats: vi.fn() } });
		const statsBtn = screen.getByLabelText('Statistiques');
		expect(statsBtn).toBeInTheDocument();
	});

	it('calls onShowRules when rules button is clicked', async () => {
		const onShowRules = vi.fn();
		render(Header, { props: { onShowRules, onShowStats: vi.fn() } });
		await fireEvent.click(screen.getByLabelText('Règles du jeu'));
		expect(onShowRules).toHaveBeenCalledOnce();
	});

	it('calls onShowStats when stats button is clicked', async () => {
		const onShowStats = vi.fn();
		render(Header, { props: { onShowRules: vi.fn(), onShowStats } });
		await fireEvent.click(screen.getByLabelText('Statistiques'));
		expect(onShowStats).toHaveBeenCalledOnce();
	});
});
