<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { listen, type UnlistenFn } from '@tauri-apps/api/event';
	import { EVENTS } from '$lib/events';
	import type { MeasurementPayload, UserConfigResponse } from '$lib/config';

	let multiplierInput = $state('');
	let angleInput = $state('');
	let angleMin = $state(0);
	let angleMax = $state(0);
	let multiplierMin = $state(0);
	let lastDistancePx = $state<number | null>(null);
	let lastPressMs = $state<number | null>(null);
	let isPressing = $state(false);
	let errorMessage = $state('');

	let unlistenMeasurement: UnlistenFn | undefined;
	let unlistenPressStarted: UnlistenFn | undefined;
	let unlistenPressEnded: UnlistenFn | undefined;
	let unlistenError: UnlistenFn | undefined;

	function filterNumericInput(e: Event) {
		const input = e.target as HTMLInputElement;
		input.value = input.value.replace(/[^\d.]/g, '').replace(/(\..*)\./g, '$1');
	}

	function handleMultiplierChange() {
		const val = parseFloat(multiplierInput);
		if (isNaN(val) || val <= multiplierMin) {
			errorMessage = `倍率无效，请输入大于 ${multiplierMin} 的数字。`;
			return;
		}
		errorMessage = '';
		invoke('set_multiplier', { multiplier: val }).catch((e) => {
			errorMessage = String(e);
		});
	}

	function handleAngleChange() {
		const val = parseFloat(angleInput);
		if (isNaN(val) || val <= angleMin || val >= angleMax) {
			errorMessage = `角度无效，请输入 ${angleMin} 到 ${angleMax} 之间的数字（不含边界）。`;
			return;
		}
		errorMessage = '';
		invoke('set_angle', { angleDeg: val }).catch((e) => {
			errorMessage = String(e);
		});
	}

	onMount(async () => {
		try {
			const cfg = await invoke<UserConfigResponse>('get_user_config');
			multiplierInput = String(cfg.multiplier);
			angleInput = String(cfg.angleDeg);
			angleMin = cfg.angleMin;
			angleMax = cfg.angleMax;
			multiplierMin = cfg.multiplierMin;
		} catch (e) {
			console.error('get_user_config failed:', e);
		}

		unlistenMeasurement = await listen<MeasurementPayload>(
			EVENTS.MEASUREMENT_UPDATED,
			(event) => {
				lastDistancePx = event.payload.distance_px;
				lastPressMs = event.payload.press_ms;
			}
		);

		unlistenPressStarted = await listen(EVENTS.PRESS_STARTED, () => {
			isPressing = true;
		});

		unlistenPressEnded = await listen(EVENTS.PRESS_ENDED, () => {
			isPressing = false;
		});

		unlistenError = await listen<{ message: string }>(EVENTS.ERROR_MESSAGE, (event) => {
			errorMessage = event.payload.message;
		});
	});

	onDestroy(() => {
		unlistenMeasurement?.();
		unlistenPressStarted?.();
		unlistenPressEnded?.();
		unlistenError?.();
	});
</script>

<main class="panel">
	<h1>追逐织梦兔小工具</h1>

	<section class="control-group">
		<label class="field-label">
			<span>距离倍率</span>
			<div class="input-row">
				<input
					type="text"
					inputmode="decimal"
					bind:value={multiplierInput}
					oninput={filterNumericInput}
					onblur={handleMultiplierChange}
					onkeydown={(e) => e.key === 'Enter' && handleMultiplierChange()}
					placeholder="例如：1"
				/>
			</div>
		</label>
		<p class="hint">按压时间(ms) = 距离(px) × 倍率</p>
	</section>

	<section class="control-group">
		<label class="field-label">
			<span>辅助线角度 (°)</span>
			<div class="input-row">
				<input
					type="text"
					inputmode="decimal"
					bind:value={angleInput}
					oninput={filterNumericInput}
					onblur={handleAngleChange}
					onkeydown={(e) => e.key === 'Enter' && handleAngleChange()}
					placeholder="例如：30"
				/>
			</div>
		</label>
		<p class="hint">辅助线与水平方向的夹角，范围 ({angleMin}°, {angleMax}°)</p>
	</section>

	<section class="result-group">
		<h2>测量结果</h2>
		{#if lastDistancePx !== null && lastPressMs !== null}
			<div class="result-row">
				<span class="result-label">距离</span>
				<span class="result-value">{lastDistancePx.toFixed(1)} px</span>
			</div>
			<div class="result-row">
				<span class="result-label">按压时间</span>
				<span class="result-value">{lastPressMs} ms</span>
			</div>
			{#if isPressing}
				<div class="pressing-indicator">按压中...</div>
			{/if}
		{:else}
			<p class="no-result">尚未测量</p>
		{/if}
	</section>

	{#if errorMessage}
		<section class="error-section">
			<p>{errorMessage}</p>
		</section>
	{/if}

	<section class="instructions">
		<h2>使用说明</h2>
		<ol>
			<li>打开游戏界面。</li>
			<li>将鼠标移动到起跳点。</li>
			<li>按 <kbd>Q</kbd> 创建两条上斜辅助线（覆盖当前屏幕）。</li>
			<li>左右移动鼠标，让高亮点对准目标位置。</li>
			<li>按 <kbd>E</kbd> 确认测量（辅助线自动隐藏）。</li>
			<li>按 <kbd>Space</kbd> 执行自动长按鼠标左键。</li>
			<li>按 <kbd>Esc</kbd> 可取消当前测量。</li>
		</ol>
		<p class="note">
			注意：请根据实际设备和游戏表现调整倍率和角度。<br />
			macOS 用户如遇 Space 无法触发按压，请前往<br />
			<strong>系统设置 → 隐私与安全性 → 辅助功能</strong><br />
			中允许本应用控制电脑。
		</p>
	</section>
</main>

<style>
	:global(body) {
		margin: 0;
		font-family:
			-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
		background: #1a1a2e;
		color: #eaeaea;
	}

	.panel {
		max-width: 400px;
		margin: 0 auto;
		padding: 24px 20px;
	}

	h1 {
		font-size: 1.4rem;
		text-align: center;
		margin-bottom: 24px;
		color: #fff;
	}

	h2 {
		font-size: 1rem;
		margin: 0 0 12px 0;
		color: #aaa;
		border-bottom: 1px solid #333;
		padding-bottom: 6px;
	}

	.control-group {
		margin-bottom: 20px;
	}

	.field-label {
		display: flex;
		flex-direction: column;
		gap: 6px;
		font-size: 0.95rem;
	}

	.input-row {
		display: flex;
		gap: 8px;
	}

	input[type='text'] {
		flex: 1;
		padding: 8px 12px;
		border: 1px solid #444;
		border-radius: 6px;
		background: #2a2a3e;
		color: #fff;
		font-size: 0.95rem;
		outline: none;
		transition: border-color 0.2s;
	}

	input[type='text']:focus {
		border-color: #00c896;
	}

	.hint {
		margin: 4px 0 0;
		font-size: 0.78rem;
		color: #777;
	}

	.result-group {
		margin-bottom: 20px;
		padding: 12px;
		background: #222240;
		border-radius: 8px;
	}

	.result-row {
		display: flex;
		justify-content: space-between;
		padding: 6px 0;
	}

	.result-label {
		color: #aaa;
	}

	.result-value {
		font-weight: 600;
		color: #00c896;
		font-variant-numeric: tabular-nums;
	}

	.no-result {
		color: #666;
		text-align: center;
		margin: 12px 0;
	}

	.pressing-indicator {
		text-align: center;
		color: #ff9800;
		font-weight: 600;
		margin-top: 8px;
		animation: pulse 0.8s infinite alternate;
	}

	@keyframes pulse {
		from {
			opacity: 0.6;
		}
		to {
			opacity: 1;
		}
	}

	.error-section {
		background: rgba(255, 60, 60, 0.15);
		border: 1px solid rgba(255, 60, 60, 0.3);
		border-radius: 6px;
		padding: 8px 12px;
		margin-bottom: 16px;
	}

	.error-section p {
		margin: 0;
		color: #ff6b6b;
		font-size: 0.85rem;
	}

	.instructions {
		margin-top: 16px;
	}

	.instructions ol {
		padding-left: 20px;
		line-height: 1.8;
		font-size: 0.88rem;
		color: #ccc;
	}

	kbd {
		display: inline-block;
		padding: 2px 6px;
		background: #333;
		border: 1px solid #555;
		border-radius: 4px;
		font-family: monospace;
		font-size: 0.85em;
	}

	.note {
		margin-top: 12px;
		font-size: 0.82rem;
		color: #888;
		line-height: 1.6;
	}
</style>
