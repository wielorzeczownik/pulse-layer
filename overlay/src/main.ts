import { DEFAULT_COLORS, hexToRgba, zoneForBpm } from './zones';

interface Config {
  calm?: string;
  normal?: string;
  high?: string;
  fast?: string;
  alarm?: string;
  panel_bg?: string;
  style?: string;
  transparent?: boolean;
}

interface WsMessage {
  config?: Config;
  // The server sends null once the ring disconnects.
  bpm?: number | null;
}

const root = document.documentElement;
const heartWidget = document.querySelector<HTMLDivElement>('#heart-widget')!;
const ecgWidget = document.querySelector<HTMLDivElement>('#ecg-widget')!;
const ecgPath = document.querySelector<SVGPathElement>('#ecg-path')!;

const widgets = {
  heart: {
    panel: heartWidget,
    value: document.querySelector<HTMLSpanElement>('#hw-bpm')!,
    beat: document.querySelector<HTMLSpanElement>('#heart')!,
  },
  pulse: {
    panel: ecgWidget,
    value: document.querySelector<HTMLSpanElement>('#ecg-bpm')!,
    beat: ecgPath,
  },
};

const colors: Record<string, string> = { ...DEFAULT_COLORS };

const state = {
  currentBpm: undefined as number | undefined,
  activeStyle: 'heart',
};

function applyConfig(config: Config): void {
  for (const key of ['calm', 'normal', 'high', 'fast', 'alarm'] as const) {
    const value = config[key];
    if (!value) continue;
    colors[key] = value;
    root.style.setProperty(`--${key}-color`, value);
  }
  if (config.panel_bg) {
    root.style.setProperty('--panel-bg', hexToRgba(config.panel_bg, 0.82));
  }
  if (config.transparent !== undefined) {
    document.body.classList.toggle('transparent', config.transparent);
  }
  if (config.style !== undefined) {
    state.activeStyle = config.style;
    heartWidget.style.display = state.activeStyle === 'heart' ? 'flex' : 'none';
    ecgWidget.style.display = state.activeStyle === 'pulse' ? 'flex' : 'none';
  }
  if (state.currentBpm !== undefined) applyBpm(state.currentBpm);
}

function applyBpm(bpm?: number): void {
  state.currentBpm = bpm;
  const { panel, value, beat } =
    state.activeStyle === 'pulse' ? widgets.pulse : widgets.heart;

  if (bpm === undefined) {
    value.textContent = '--';
    panel.className = 'panel off';
    panel.style.borderColor = '';
    return;
  }

  const zone = zoneForBpm(bpm);
  const color = colors[zone.cls];
  value.textContent = String(bpm);
  panel.className = `panel ${zone.cls}`;
  panel.style.borderColor = hexToRgba(color, zone.borderA);
  if (beat === ecgPath) ecgPath.style.stroke = color;

  // The keyframes last 1s (one beat at 60 bpm). Changing the playback rate keeps
  // the current phase, while changing animation-duration would make the beat jump.
  // Skip CSS transitions (the zone color fade), only the beat follows the pulse.
  for (const animation of beat.getAnimations()) {
    if (animation instanceof CSSAnimation)
      animation.updatePlaybackRate(bpm / 60);
  }
}

function connect(): void {
  const ws = new WebSocket('ws://localhost:9000/ws');
  ws.addEventListener('message', (event: MessageEvent<string>) => {
    try {
      const message = JSON.parse(event.data) as WsMessage;
      if (message.config !== undefined) applyConfig(message.config);
      if (message.bpm !== undefined) applyBpm(message.bpm ?? undefined);
    } catch {
      // ignore malformed frames
    }
  });
  ws.addEventListener('close', () => {
    applyBpm();
    setTimeout(connect, 2000);
  });
  ws.addEventListener('error', () => ws.close());
}

connect();
