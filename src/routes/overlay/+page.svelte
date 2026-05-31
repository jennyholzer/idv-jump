<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { listen, type UnlistenFn } from '@tauri-apps/api/event';
	import { getCurrentWindow } from '@tauri-apps/api/window';
	import { EVENTS } from '$lib/events';
	import { calculateFocusPoint } from '$lib/geometry';
	import {
		DEFAULT_CONFIG,
		type Point,
		type OverlayConfig,
		type ShowOverlayPayload
	} from '$lib/config';

	let canvas: HTMLCanvasElement;
	let ctx: CanvasRenderingContext2D | null = null;

	let measuring = $state(false);
	let origin = $state<Point | null>(null);
	let mouse = $state<Point>({ x: 0, y: 0 });
	let config = $state<OverlayConfig>({ ...DEFAULT_CONFIG });

	let animFrameId: number | undefined;
	let unlistenShow: UnlistenFn | undefined;
	let unlistenHide: UnlistenFn | undefined;

	function resizeCanvas() {
		if (!canvas) return;
		const dpr = window.devicePixelRatio || 1;
		canvas.width = Math.floor(window.innerWidth * dpr);
		canvas.height = Math.floor(window.innerHeight * dpr);
		canvas.style.width = window.innerWidth + 'px';
		canvas.style.height = window.innerHeight + 'px';
		ctx = canvas.getContext('2d');
		if (ctx) {
			ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
		}
	}

	function draw() {
		if (!ctx) return;
		const w = window.innerWidth;
		const h = window.innerHeight;

		ctx.clearRect(0, 0, w, h);

		if (!origin || !measuring) {
			animFrameId = requestAnimationFrame(draw);
			return;
		}

		const angle = (config.angleDeg * Math.PI) / 180;
		const rayLength = Math.hypot(w, h) * 2;

		// Left-upper ray endpoint
		const leftEnd: Point = {
			x: origin.x - Math.cos(angle) * rayLength,
			y: origin.y - Math.sin(angle) * rayLength
		};

		// Right-upper ray endpoint
		const rightEnd: Point = {
			x: origin.x + Math.cos(angle) * rayLength,
			y: origin.y - Math.sin(angle) * rayLength
		};

		const { focusPoint, distancePx, side } = calculateFocusPoint(origin, mouse, config.angleDeg);
		const pressMs = Math.round(distancePx * config.multiplier);

		// Draw inactive ray (left)
		ctx.beginPath();
		ctx.moveTo(origin.x, origin.y);
		ctx.lineTo(leftEnd.x, leftEnd.y);
		ctx.strokeStyle = side === 'left' ? config.activeLineColor : config.lineColor;
		ctx.lineWidth = side === 'left' ? config.lineWidth + 1 : config.lineWidth;
		ctx.stroke();

		// Draw inactive ray (right)
		ctx.beginPath();
		ctx.moveTo(origin.x, origin.y);
		ctx.lineTo(rightEnd.x, rightEnd.y);
		ctx.strokeStyle = side === 'right' ? config.activeLineColor : config.lineColor;
		ctx.lineWidth = side === 'right' ? config.lineWidth + 1 : config.lineWidth;
		ctx.stroke();

		// Draw highlight segment (origin -> focusPoint)
		ctx.beginPath();
		ctx.moveTo(origin.x, origin.y);
		ctx.lineTo(focusPoint.x, focusPoint.y);
		ctx.strokeStyle = config.activeLineColor;
		ctx.lineWidth = config.lineWidth + 1;
		ctx.stroke();

		// Draw origin point
		ctx.beginPath();
		ctx.arc(origin.x, origin.y, 6, 0, Math.PI * 2);
		ctx.fillStyle = config.pointColor;
		ctx.fill();

		// Draw focus point
		ctx.beginPath();
		ctx.arc(focusPoint.x, focusPoint.y, 7, 0, Math.PI * 2);
		ctx.fillStyle = config.activeLineColor;
		ctx.fill();
		ctx.beginPath();
		ctx.arc(focusPoint.x, focusPoint.y, 4, 0, Math.PI * 2);
		ctx.fillStyle = '#fff';
		ctx.fill();

		// Draw text
		if (config.showText) {
			const textX = focusPoint.x + 16;
			const textY = focusPoint.y - 10;

			ctx.font = '14px monospace';
			ctx.fillStyle = 'rgba(255, 255, 255, 0.9)';
			ctx.fillText(`距离: ${distancePx.toFixed(1)} px`, textX, textY);
			ctx.fillText(`按压: ${pressMs} ms`, textX, textY + 18);
		}

		// Draw instruction hint at top
		ctx.font = '13px sans-serif';
		ctx.fillStyle = 'rgba(255, 255, 255, 0.6)';
		ctx.textAlign = 'center';
		ctx.fillText('移动鼠标选择目标 | E 确认 | Esc 取消', w / 2, 30);
		ctx.textAlign = 'start';

		animFrameId = requestAnimationFrame(draw);
	}

	function handleMouseMove(e: MouseEvent) {
		mouse = { x: e.clientX, y: e.clientY };
	}

	async function handleKeyDown(e: KeyboardEvent) {
		if (e.key === 'e' || e.key === 'E') {
			if (!measuring || !origin) return;
			e.preventDefault();

			const { distancePx } = calculateFocusPoint(origin, mouse, config.angleDeg);
			const pressMs = Math.round(distancePx * config.multiplier);

			try {
				await invoke('set_last_measurement', {
					distancePx,
					pressMs
				});
			} catch (err) {
				console.error('set_last_measurement failed:', err);
			}

			await hideOverlay();
		} else if (e.key === 'Escape') {
			e.preventDefault();
			await hideOverlay();
		}
	}

	function clearCanvas() {
		if (ctx) {
			ctx.clearRect(0, 0, window.innerWidth, window.innerHeight);
		}
	}

	async function hideOverlay() {
		measuring = false;
		origin = null;
		clearCanvas();
		const win = getCurrentWindow();
		await win.hide();
	}

	onMount(async () => {
		resizeCanvas();
		window.addEventListener('resize', resizeCanvas);
		animFrameId = requestAnimationFrame(draw);

		unlistenShow = await listen<ShowOverlayPayload>(EVENTS.SHOW_OVERLAY, async (event) => {
			// Reset state and clear canvas BEFORE showing to avoid residual frames
			measuring = false;
			origin = null;
			resizeCanvas();
			clearCanvas();

			// Now set new state
			origin = event.payload.origin;
			config = { ...DEFAULT_CONFIG, ...event.payload.config };
			measuring = true;
			mouse = { ...origin! };

			// Show window after state is ready
			const win = getCurrentWindow();
			await win.show();
			await win.setFocus();
		});

		unlistenHide = await listen(EVENTS.HIDE_OVERLAY, async () => {
			await hideOverlay();
		});
	});

	onDestroy(() => {
		window.removeEventListener('resize', resizeCanvas);
		if (animFrameId !== undefined) cancelAnimationFrame(animFrameId);
		unlistenShow?.();
		unlistenHide?.();
	});
</script>

<svelte:window onmousemove={handleMouseMove} onkeydown={handleKeyDown} />

<canvas bind:this={canvas}></canvas>

<style>
	:global(html),
	:global(body) {
		margin: 0;
		padding: 0;
		width: 100%;
		height: 100%;
		overflow: hidden;
		background: transparent;
	}

	canvas {
		display: block;
		background: transparent;
	}
</style>
