import { createRequire } from 'node:module';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

// Resolve Playwright from the developer's environment, outside the app bundle.
const { chromium } = createRequire(import.meta.url)('playwright');
const asset = (name) => fileURLToPath(new URL('../static/' + name, import.meta.url));
const favicon = readFileSync(asset('favicon.svg'), 'utf8');
const font = readFileSync(
	new URL(
		'../node_modules/@fontsource-variable/dm-sans/files/dm-sans-latin-wght-normal.woff2',
		import.meta.url
	)
).toString('base64');

const card = `
<style>
	@font-face {font-family:DM;src:url(data:font/woff2;base64,${font});font-weight:100 1000}
	body {background:#f6f8ff;color:#121e46;font:650 46px DM;letter-spacing:-.03em;
		display:grid;place-content:center;text-align:center;gap:46px;}
	div {display:flex;gap:18px}
	b {display:grid;place-items:center;width:158px;height:158px;font:900 102px DM;line-height:1;
		background:#204cff;color:white;border-radius:12%}
	b:nth-child(4) {background:#ffbf16;color:#24202a;border-radius:50%}
</style>
<div><b>S</b><b>U</b><b>T</b><b>O</b><b>M</b></div>
<span>Un mot par jour. Six essais.</span>`;

const browser = await chromium.launch();
try {
	const page = await browser.newPage();
	async function render(name, html, width, height) {
		await page.setViewportSize({ width, height });
		await page.setContent(
			`<!doctype html><style>body{margin:0;height:100vh}svg{display:block}</style>${html}`
		);
		await page.evaluate('document.fonts.ready');
		await page.screenshot({ path: asset(name), omitBackground: true });
	}
	await render('favicon-512.png', favicon, 512, 512);
	await render('apple-touch-icon.png', favicon, 180, 180);
	await render('og-image.png', card, 1200, 630);
} finally {
	await browser.close();
}
