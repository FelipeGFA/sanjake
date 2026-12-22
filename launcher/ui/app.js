// SANJAKE - launcher Tauri + HTML.
// Toda a interface é construída a partir do estado lido pelo backend (options.ini,
// settings.ini, bindings.ini, launcher.ini, launcher-ui.ini e hardware).
import { locale, setLocale, t, translateError } from './i18n.js';

const T = window.__TAURI__;
const invoke = (cmd, args) => T.core.invoke(cmd, args).catch(error => { throw translateError(error); });
const dialogOpen = (opts) => T.dialog.open({ ...opts, title: t(opts.title) });
const getWindow = () => T.window.getCurrentWindow();

const ICONS = {
  overview: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M4 13.5 12 4l8 9.5"/><path d="M6 12v8.5h12V12"/><path d="M10 20.5v-5h4v5"/></svg>',
  game: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 7.5h9a4.5 4.5 0 0 1 4.4 5.4l-.7 3.4a2.3 2.3 0 0 1-4 1l-1.5-1.8h-5.4l-1.5 1.8a2.3 2.3 0 0 1-4-1l-.7-3.4A4.5 4.5 0 0 1 7.5 7.5Z"/><path d="M8.5 10v4M6.5 12h4"/><circle cx="16" cy="11" r=".8" fill="currentColor" stroke="none"/><circle cx="18" cy="13.2" r=".8" fill="currentColor" stroke="none"/></svg>',
  image: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4.5" width="18" height="15" rx="2.5"/><circle cx="8.5" cy="10" r="1.6"/><path d="m4 17 5.2-4.8 3.6 3.2 2.7-2.2L20 17.5"/></svg>',
  quality: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3.5 14.7 9l6 .9-4.35 4.25 1.03 6L12 17.3l-5.38 2.85 1.03-6L3.3 9.9l6-.9L12 3.5Z"/></svg>',
  world: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="8.5"/><path d="M3.7 12h16.6M12 3.5c2.4 2.3 3.6 5.2 3.6 8.5s-1.2 6.2-3.6 8.5c-2.4-2.3-3.6-5.2-3.6-8.5S9.6 5.8 12 3.5Z"/></svg>',
  memory: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><rect x="6.5" y="6.5" width="11" height="11" rx="2"/><path d="M9.5 3.5v3M14.5 3.5v3M9.5 17.5v3M14.5 17.5v3M3.5 9.5h3M3.5 14.5h3M17.5 9.5h3M17.5 14.5h3"/><rect x="10" y="10" width="4" height="4" rx=".7"/></svg>',
  gpu: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="6.5" width="18" height="10" rx="2"/><circle cx="9.5" cy="11.5" r="2.1"/><path d="M15 9.5h3M15 13.5h3M6 16.5v2.5M18 16.5v2.5"/></svg>',
  shaders: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3.5 20 8v8l-8 4.5L4 16V8l8-4.5Z"/><path d="M4 8l8 4.5L20 8M12 12.5v8"/></svg>',
  keyboard: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><rect x="2.5" y="6" width="19" height="12" rx="2"/><path d="M6 9.5h1M9.5 9.5h1M13 9.5h1M16.5 9.5h1M8 13.5h8"/></svg>',
  tools: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M14.5 6.5a3.5 3.5 0 0 0-4.6 4.6L4 17v2.5h2.5l5.9-5.9a3.5 3.5 0 0 0 4.6-4.6l-2.1 2.1-2.4-.6-.6-2.4 2.6-1.6Z"/></svg>',
  search: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="10.5" cy="10.5" r="6"/><path d="m15.2 15.2 4.6 4.6"/></svg>',
  folder: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M3.5 6.5h6l2 2h9v9.5a1.5 1.5 0 0 1-1.5 1.5h-14A1.5 1.5 0 0 1 3.5 18V6.5Z"/></svg>',
  play: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M7 4.5v15l12-7.5L7 4.5Z"/></svg>',
  stop: '<svg viewBox="0 0 24 24" fill="currentColor"><rect x="6" y="6" width="12" height="12" rx="1.5"/></svg>',
  save: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M5 4h11l3 3v13H5V4Z"/><path d="M8 4v5h7V4M8 20v-6h8v6"/></svg>',
  refresh: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20 11a8 8 0 1 0-2.2 5.5"/><path d="M20 4.5V11h-6.2"/></svg>',
  trash: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4.5 7h15M9.5 7V4.5h5V7M6.5 7l.8 12.5h9.4L17.5 7"/></svg>',
  gauge: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M4 17a8 8 0 1 1 16 0"/><path d="m12 14 4-5"/><circle cx="12" cy="15" r="1.2" fill="currentColor" stroke="none"/></svg>',
  balance: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v16M6 7h12M6 7l-3 6h6L6 7ZM18 7l-3 6h6l-3-6Z"/><path d="M8 20h8"/></svg>',
  star: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4 14.4 9l5.4.8-3.9 3.8.9 5.4-4.8-2.5L7.2 19l.9-5.4L4.2 9.8 9.6 9 12 4Z"/></svg>',
  feather: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M19 5c-5 0-10 5-11 12l-2 2"/><path d="M19 5c0 6-4.5 10-10.5 11"/><path d="M11.5 10.5 15 14"/></svg>',
  layers: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4 4 8l8 4 8-4-8-4Z"/><path d="m4 12 8 4 8-4M4 16l8 4 8-4"/></svg>',
  shield: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3.5 19 6v5.5c0 4.4-2.7 7.4-7 9-4.3-1.6-7-4.6-7-9V6l7-2.5Z"/></svg>',
  flame: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3.5c4.5 4.2 6.5 7.2 6.5 10.5a6.5 6.5 0 1 1-13 0c0-1.8.7-3.3 2.1-5.2.4 2 1.1 3 2.3 3.7-.2-3.4.4-6.1 2.1-9Z"/></svg>',
  wand: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="m4.5 19.5 11-11 2 2-11 11h-2v-2Z"/><path d="M16.5 4v3M15 5.5h3M20 9v2M19 10h2M8 4v2M7 5h2"/></svg>',
  warn: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4 21 20H3L12 4Z"/><path d="M12 10v4.5M12 17.2v.2"/></svg>',
  info: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="12" cy="12" r="8.5"/><path d="M12 11v5M12 8v.2"/></svg>',
  min: '<svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.2"><path d="M1.5 6h9"/></svg>',
  max: '<svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.2"><rect x="2" y="2" width="8" height="8" rx=".6"/></svg>',
  close: '<svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"><path d="M2.2 2.2 9.8 9.8M9.8 2.2 2.2 9.8"/></svg>',
  mark: '<svg viewBox="0 0 40 40"><defs><linearGradient id="sg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#2a1a16"/><stop offset="1" stop-color="#4b2417"/></linearGradient></defs><rect x="1" y="1" width="38" height="38" rx="11" fill="url(#sg)" stroke="#6a3827"/><path d="M27 12.2c-4.5-1-10 .3-11.9 4.6-1.7 3.9 2.2 5.4 7.1 6.8 3.8 1.1 4.7 3.4 2.4 5.6-2.4 2.3-7 2.5-11.2 1.2" fill="none" stroke="#ff7948" stroke-width="3.4" stroke-linecap="round"/><path d="M9.5 31.5c5.4 2 13.6 1.2 19.4-2.8" fill="none" stroke="#ffba85" stroke-width="1.3" stroke-linecap="round" opacity=".7"/></svg>',
};
function icon(name, cls = '') {
  const span = document.createElement('span');
  span.className = 'ico ' + cls;
  span.innerHTML = ICONS[name] || '';
  return span;
}

const NAV = [
  ['overview', 'Início', 'overview'], ['profiles', 'Perfis', 'balance'],
  ['game', 'Ajustes', 'quality'], ['controls', 'Controles', 'keyboard'], ['tools', 'Suporte', 'tools'],
];
const SETTINGS = [
  ['game', 'Básico'], ['image', 'Imagem'], ['quality', 'Detalhes'], ['world', 'Mundo'],
  ['memory', 'Som e memória'], ['gpu', 'Desempenho'], ['shaders', 'Shaders'],
];

const LABELS = {
  default: 'Padrão', on: 'Ligado', off: 'Desligado', auto: 'Automático', full: 'Completo', medium: 'Médio',
  low: 'Baixo', high: 'Alto', ultra: 'Ultra', small: 'Compacto', exact: 'Exato', all: 'Todos', fast: 'Núcleos rápidos',
  free: 'Livre (Windows)', title: 'Do jogo', mnk: 'Mouse e teclado', pad: 'Controle', drawn: 'Só os usados antes',
  keep: 'Manter o TAA do jogo', xbox: 'Xbox (jogo)', playstation: 'PlayStation', keys: 'Teclas do teclado',
  antilag2: 'AMD Anti-Lag 2', reflex: 'NVIDIA Reflex', boost: 'Reflex + Boost', strong: 'Forte', weak: 'Fraco',
  dynamic: 'Dinâmica', blue: 'Azul', red: 'Vermelho', amber: 'Âmbar', magenta: 'Magenta', white: 'Branco',
  'top-left': 'Superior esquerdo', 'top-right': 'Superior direito', 'bottom-left': 'Inferior esquerdo', 'bottom-right': 'Inferior direito',
  black: 'Preto', plum: 'Ameixa', graphite: 'Grafite', navy: 'Marinho', petrol: 'Petróleo', forest: 'Verde floresta',
  wine: 'Vinho', violet: 'Violeta', brown: 'Marrom', midnight: 'Meia-noite', map: 'Mapa', split: 'Dividido',
};

const SPECIAL_LABELS = {
  controls: { auto: 'Automático', mnk: 'Mouse e teclado', pad: 'Controle' },
  prompts: { auto: 'Automático', xbox: 'Xbox (jogo)', playstation: 'PlayStation', keys: 'Teclas do teclado' },
  game_language: {
    'pt-br': 'Português (Brasil)', 'en-us': 'English (US)', 'es-es': 'Español (España)', 'es-mx': 'Español (México)',
    'fr-fr': 'Français', 'de-de': 'Deutsch', 'it-it': 'Italiano', 'pl-pl': 'Polski', 'ru-ru': 'Русский', 'ja-jp': '日本語',
    'ko-kr': '한국어', 'zh-cn': '中文 (简体)', 'zh-tw': '中文 (繁體)',
  },
  anisotropy: { default: 'Padrão do jogo', '2': '2x', '4': '4x', '8': '8x', '16': 'Ligado' },
  ds_lightbar: { dynamic: 'Dinâmica', off: 'Desligada', blue: 'Azul', red: 'Vermelho', amber: 'Âmbar', magenta: 'Magenta', white: 'Branco' },
  ds_trigger_strength: { strong: 'Forte', medium: 'Médio', weak: 'Fraco', off: 'Desligado' },
  ds_touchpad: { off: 'Desligado', map: 'Mapa', auto: 'Automático', split: 'Dividido' },
  fsr_version: { default: 'Padrão (mais nova)', '4.1.2': 'FSR 4.1.2', '3.1.6': 'FSR 3.1.6', '2.3.4': 'FSR 2.3.4', modified: 'FSR 4.1 modificado (INT8)' },
  fsr_fg_version: { default: 'Padrão (mais nova)', '3.1': '3.1', '4.0': '4.0 (RX 9000, experimental)' },
  dlss_preset: { a: 'A', b: 'B', c: 'C', d: 'D', e: 'E', f: 'F', g: 'G', h: 'H', i: 'I', j: 'J', k: 'K', l: 'L', m: 'M', n: 'N', o: 'O' },
  panel_corner: { 'top-left': 'Superior esquerdo', 'top-right': 'Superior direito', 'bottom-left': 'Inferior esquerdo', 'bottom-right': 'Inferior direito' },
  panel_color: { black: 'Preto', plum: 'Ameixa', graphite: 'Grafite', navy: 'Marinho', petrol: 'Petróleo', forest: 'Verde floresta', wine: 'Vinho', violet: 'Violeta', brown: 'Marrom', midnight: 'Meia-noite' },
  resolution: { default: 'Padrão do jogo' },
  language: { default: 'Padrão do jogo' },
  upscaler: { default: 'Padrão (automático)', fsr: 'FSR (AMD)', dlss: 'DLSS (NVIDIA)', off: 'Do jogo (sem geração)' },
  upscaler_mode: { default: 'Padrão', native: 'Nativa', 'ultra quality': 'Ultra qualidade (77%)', quality: 'Qualidade (67%)', balanced: 'Equilibrado (58%)', performance: 'Desempenho (50%)', 'ultra performance': 'Ultra desempenho (33%)' },
  texture_detail: { default: 'Padrão do jogo', full: 'Completo', '1 level down': 'Um nível abaixo', '2 levels down': 'Dois níveis abaixo' },
  motion_blur: { default: 'Padrão do jogo', off: 'Desligado', on: 'Ligado' },
  first_person: { default: 'Padrão do jogo', off: 'Desligado', on: 'Ligado' },
  darner_mouse: { default: 'Padrão do jogo', off: 'Desligado (controle)', on: 'Ligado (câmera 1:1)' },
  borderless: { default: 'Padrão do jogo', off: 'Em janela', on: 'Sem bordas' },
  language_menu: { default: 'Padrão do jogo', en: 'English', 'pt-BR': 'Português (Brasil)', es: 'Español', de: 'Deutsch', fr: 'Français', it: 'Italiano', pl: 'Polski', tr: 'Türkçe', ru: 'Русский', 'zh-CN': '中文 (简体)', 'zh-TW': '中文 (繁體)' },
  window_mode: { windowed: 'Em janela', borderless: 'Tela cheia sem bordas', fullscreen: 'Tela cheia' },
  fg_backend: { default: 'Padrão', ngx: 'Do sanjake (NGX)', streamline: 'NVIDIA Streamline' },
  dlss_version: { newest: 'Mais nova (transformer / preset M)', '310.5.3': '310.5.3', '3.7.20': '3.7.20 (modelo CNN, mais leve)' },
  audio_lock: { auto: 'Automático', on: 'Ligado', off: 'Desligado' },
  frame_generation: {},
  low_latency: { antilag2: 'AMD Anti-Lag 2', reflex: 'NVIDIA Reflex', boost: 'NVIDIA Reflex + Boost', off: 'Desligado' },
  frame_gen_ui: {
    off: 'Desligado', xess2x: 'Intel XeSS 2× (padrão)', xess3x: 'Intel XeSS 3× (Intel Arc, demais 2×)', xess4x: 'Intel XeSS 4× (Intel Arc, demais 2×)',
    fsr2x: 'FSR 2×', fsr3x: 'FSR 3× (2× se incompatível)', fsr4x: 'FSR 4× (2× se incompatível)',
    dlss2x: 'DLSS 2× (somente NVIDIA)', dlss3x: 'DLSS 3× (NVIDIA RTX 50)', dlss4x: 'DLSS 4× (NVIDIA RTX 50)',
    mvfg2x: 'MVFG 2× (do sanjake, qualquer placa)', mvfg3x: 'MVFG 3×', mvfg4x: 'MVFG 4×',
  },
  sharpening_ui: { default: 'Padrão', off: 'Desligado', '0.1': '0,1', '0.2': '0,2', '0.3': '0,3', '0.4': '0,4', '0.5': '0,5', '0.6': '0,6', '0.7': '0,7', '0.8': '0,8', '0.9': '0,9', '1': '1,0 (máxima)' },
  console_ui: { x: 'Xbox Series X', s: 'Xbox Series S' },
};

const NEW_OPTION_DEFAULTS = {
  monitor: 'primary', screen_size: 'on', display_size: '', fg_backend: 'ngx', dlss_version: 'newest',
  amd_texture_distance: 'off', audio_lock: 'auto', weather_fix: 'off', priority: 'on', mmcss: 'on',
  pipelines_all: 'off', sdl_pads: 'off', upscaler_scale: 'default', rt_omm: 'off',
};

const RUNTIME_DEFAULTS = {
  card_budget: 'default', stream_budget: 'default', kept_mips_mb: 'default', subrender_workers: 'default', pipeline_bg_threads: 'default',
  audio_gain: 'default', audio_reverb: 'on', gpu_debug: 'on', pipeline_wait: 'full', pipeline_hold: 'drawn',
  fg_proxy: 'off', game_taa: 'auto', heap_first_lane: 'default', fsr_fg_version: 'default', cpu_cores: 'fast',
  compile_threads: 'default', wave_lanes: 'default', skip_intro: 'on', perf_overlay: 'small', card_times: 'off', mods: 'on',
  shader_replace: 'on', mesh_counts: 'default', heap_nonuniform: 'default', no_live_quads: 'default',
  amd_leave_out: 'default', byte_views: 'default', defer_discards: 'off', fg_hudless: 'off',
};

const RESOLUTIONS = ['default', '3840x2160', '3840x2400', '5120x2160', '3840x1600', '3440x1440', '2560x1440', '2560x1080', '1920x1080', '1600x900', '1680x1050', '1664x936', '1280x800', '1280x720', '5120x1440', '3840x1080'];

const ULTRA_SETTING_KEYS = [
  'directional_shadow_quality', 'global_illumination_quality', 'lighting_quality', 'local_shadow_quality',
  'mirror_quality', 'particle_quality', 'reflection_quality', 'subsurface_scatter_quality', 'tessellation',
  'volumetrics_quality', 'water_quality', 'alpha_transmission', 'bvh_quality', 'decal_quality',
  'deepsurface_quality', 'fur_display_quality', 'hair_gpu_memory_budget', 'hair_simulation_quality',
  'texture_streaming_quality', 'people_texture_limit', 'people_props_texture_limit', 'pom_quality',
  'rt_directional_shadows', 'rt_local_shadows', 'shadow_alpha_shadow_quality', 'shadow_grass_shadows',
  'shadow_soft_shadows', 'tree_quality', 'imposter_quality', 'vehicle_texture_limit',
  'volumetrics_lighting_quality', 'water_lighting_quality', 'water_simulation_quality',
  'water_surface_wave_sim_quality', 'water_tessellation_quality', 'weapon_texture_limit', 'timecycle_quality',
];

const PLAYER_DEFAULTS = {
  MoveUp: 'W', MoveDown: 'S', MoveLeft: 'A', MoveRight: 'D', RT: 'Mouse1', LT: 'Mouse2', A: 'Shift, Enter',
  B: 'R, Backspace', X: 'Space', Y: 'F', LB: 'Tab', RB: 'Q', LS: 'Ctrl', RS: 'Mouse3', Menu: 'Esc', View: 'V',
  DpadUp: 'Up', DpadDown: 'Down', DpadLeft: 'Left', DpadRight: 'Right',
};

let state = null;
let maps = { settingByKey: {}, engineByKey: {}, runtimeByKey: {}, labelByKey: {} };
let currentPage = 'overview';
let dirty = false;
let dirtyEpoch = 0;
let savingPromise = null;
let saveTimer = null;
let gameRunning = false;
let cacheBytes = null;
let lastProfile = null;
let pageSearch = '';
let lastLaunchError = '';
let xessBusy = false;
let fsrModBusy = false;
let fsrModChoices = null;
let fsrModChoice = '';
let fsrModListError = '';
let fsrModLoading = false;
let lastStandardFsr = 'default';
let benchLoaded = false;
let benchList = [];
let benchDuration = 90;
let benchRuns = 1;
let benchWarmup = false;
let benchSelectedRoute = null;
let virageTrack = 'vodka-gate';
let virageVisual = false;
const VIRAGE_TRACK_OPTIONS = [
  ['vodka-gate', 'Suite: Vodka Gate (3 zonas)'],
  ['vodka-visual-gate', 'Suite: Vodka Visual Gate (2 zonas)'],
  ['vodka-fast-drive-visual', 'Suite: Fast Drive Visual (180 km/h)'],
  ['vodka-visual-all-zones', 'Suite: Todas as 7 zonas'],
  ['vodka-rain-gate', 'Suite: Rain Gate (chuva dia/noite)'],
  ['all', 'Suite: Tudo (7 zonas + chuva)'],
  ['jason-house', 'Zona: Jason House (dia/noite)'],
  ['vice-city-downtown-1', 'Zona: Vice City Downtown 1 (dia/noite)'],
  ['fast-drive', 'Zona: Fast Drive (alta velocidade)'],
  ['abismo-key-road', 'Zona: Abismo Key Road (dia/noite)'],
  ['atlantic-coast', 'Zona: Atlantic Coast (dia/noite)'],
  ['emerald-spring', 'Zona: Emerald Spring (dia/noite)'],
  ['port-gellhorn-road', 'Zona: Port Gellhorn Road (dia/noite)'],
  ['rain-day-night', 'Zona: Rain Day/Night (chuva local)'],
];
let benchStateCache = null;
let benchWasRunning = false;
let updateVersion = '';
let updatePackaged = false;
let updateCheck = 'idle';
let updateRelease = null;
let updateError = '';
let updateBusy = false;

// ---------- DOM helpers ----------
function tr(pt, en) { return locale === 'en' ? en : pt; }
function h(tag, props, ...children) {
  const node = document.createElement(tag);
  if (props) {
    for (const [k, v] of Object.entries(props)) {
      if (v === undefined || v === null || v === false) continue;
      if (k === 'class') node.className = v;
      else if (k === 'text') node.textContent = t(v);
      else if (k === 'html') node.innerHTML = v;
      else if (k === 'value') node.value = v;
      else if (k === 'checked') node.checked = !!v;
      else if (k === 'disabled') node.disabled = !!v;
      else if (k.startsWith('on') && typeof v === 'function') node.addEventListener(k.slice(2).toLowerCase(), v);
      else if (k === 'dataset') Object.assign(node.dataset, v);
      else if (v === true) node.setAttribute(k, '');
      else node.setAttribute(k, ['title', 'aria-label', 'placeholder'].includes(k) ? t(v) : v);
    }
  }
  for (const child of children.flat(Infinity)) {
    if (child === null || child === undefined || child === false) continue;
    node.append(child.nodeType ? child : document.createTextNode(t(String(child))));
  }
  return node;
}
function clear(node) { while (node.firstChild) node.removeChild(node.firstChild); }

function toast(message, kind = '') {
  const root = document.getElementById('toastRoot');
  if (!root) return;
  const t = h('div', { class: 'toast ' + kind }, String(message));
  root.append(t);
  setTimeout(() => { t.style.opacity = '0'; t.style.transform = 'translateY(5px)'; t.style.transition = 'all .2s'; setTimeout(() => t.remove(), 220); }, 4200);
}

function confirmModal({ title, message, lines = [], confirmLabel = 'Aplicar', cancelLabel = 'Cancelar', danger = false, cancelHidden = false }) {
  return new Promise((resolve) => {
    const root = document.getElementById('modalRoot');
    clear(root);
    const previous = document.activeElement;
    const app = document.getElementById('app');
    app.inert = true;
    const close = (answer) => { app.inert = false; clear(root); previous?.focus(); document.removeEventListener('keydown', keyHandler); resolve(answer); };
    const keyHandler = (e) => { if (e.key === 'Escape') close(false); };
    document.addEventListener('keydown', keyHandler);
    const body = h('div', { class: 'modal-body' }, message || '');
    if (lines.length) {
      const ul = h('ul', { class: 'modal-list' });
      for (const line of lines) ul.append(h('li', null, line));
      body.append(h('section', { class: 'expanded' }, h('h3', null, tr('Alterações (', 'Changes (') + lines.length + ')'), ul));
    }
    const foot = h('div', { class: 'modal-foot' });
    if (!cancelHidden) foot.append(h('button', { class: 'btn ghost', onclick: () => close(false) }, cancelLabel));
    foot.append(h('button', { class: 'btn ' + (danger ? 'danger' : 'primary'), onclick: () => close(true) }, confirmLabel));
    const modal = h('div', { class: 'modal', role: 'dialog', 'aria-modal': 'true', 'aria-label': title },
      h('div', { class: 'modal-head' }, h('div', { class: 'modal-title' }, title)),
      body,
      foot,
    );
    const backdrop = h('div', { class: 'modal-backdrop', onclick: (e) => { if (e.target === backdrop) close(false); } }, modal);
    root.append(backdrop);
    foot.querySelector('button').focus();
  });
}

// ---------- State helpers ----------
const hw = () => state.hardware || {};
const rawOpt = (k) => state.options[k];
const rawSet = (k) => state.settings[k];
const rawPref = (k) => state.prefs[k];
const opt = (k, fb = '') => (k in state.options && state.options[k] !== '' ? state.options[k] : fb);
const pref = (k, fb = '') => (k in state.prefs ? state.prefs[k] : fb);

function consoleLabel(c) { return c === 's' ? 'Xbox Series S' : 'Xbox Series X'; }
function fmtBytes(bytes) {
  if (bytes == null) return '';
  if (bytes >= 1024 ** 3) return (bytes / 1024 ** 3).toLocaleString(locale, { minimumFractionDigits: 2, maximumFractionDigits: 2 }) + ' GB';
  return Math.max(0, Math.round(bytes / 1024 / 1024)) + ' MB';
}
function labelFor(key, value, choices) {
  const sp = SPECIAL_LABELS[key];
  if (sp && Object.prototype.hasOwnProperty.call(sp, value)) return sp[value];
  if (Array.isArray(choices) && choices.length && choices.every((c) => ['default', '0', '1'].includes(c)) && choices.includes('0') && choices.includes('1')) {
    if (value === '0') return 'Desligado';
    if (value === '1') return 'Ligado';
  }
  if (Object.prototype.hasOwnProperty.call(LABELS, value)) return LABELS[value];
  if (key === 'resolution' && value !== 'default') return value.replace('x', ' × ');
  if (key === 'dstorage_cache_gb') return value === 'default' ? 'Padrão' : `${value} GB`;
  if (key === 'hdr_paper_white' || key === 'hdr_max_nits') return `${value} nits`;
  if (key === 'panel_scale' || key === 'panel_opacity') return `${value}%`;
  if (key === 'pipeline_wait') return value === 'full' ? 'Espera completa' : `${value} ms`;
  if (key === 'stream_budget' || key === 'kept_mips_mb') return value === 'default' ? 'Padrão' : `${value} MB`;
  if (key === 'perf_overlay') return { small: 'Compacto', '0': 'Desligado', '1': 'Médio', full: 'Completo' }[value] || value;
  if (key === 'ds_lightbar' && /^[0-9a-f]{6}$/i.test(value)) return '#' + value.toUpperCase();
  return String(value);
}
function labelOf(key, value) {
  const d = maps.labelByKey[key];
  return labelFor(key, value, d && d.choices);
}
function optionLabel(key) {
  const d = maps.labelByKey[key];
  return d ? d.label : key;
}

function getSetting(key, fb = 'default') {
  const v = state.settings[key];
  return v === undefined || v === '' ? fb : v;
}
function setSettingRaw(key, value) { state.settings[key] = String(value); }
function setOptionRaw(key, value) { state.options[key] = String(value); }
function setPrefRaw(key, value) { state.prefs[key] = String(value); }

// Derived controls
function getWindowMode() {
  const o = state.options.window_mode;
  if (o && o !== 'default') return o;
  if (state.settings.borderless === 'on') return 'borderless';
  if (state.settings.borderless === 'off') return 'windowed';
  return 'windowed';
}
function applyWindowMode(v) {
  setOptionRaw('window_mode', v);
  setSettingRaw('borderless', v === 'borderless' ? 'on' : 'off');
}
function getFrameRate() {
  const of = parseInt(state.options.frame_rate, 10);
  if (!Number.isNaN(of) && of >= 15 && of <= 240) return of;
  const sf = parseInt(state.settings.frame_rate, 10);
  if (!Number.isNaN(sf) && sf >= 15 && sf <= 240) return sf;
  return 60;
}
function applyFrameRate(n) {
  const v = Math.max(15, Math.min(240, Math.round(Number(n) || 60)));
  if ([30, 40, 60, 120, 240].includes(v)) {
    setOptionRaw('frame_rate', 'default');
    setSettingRaw('frame_rate', String(v));
  } else {
    setOptionRaw('frame_rate', String(v));
    setSettingRaw('frame_rate', 'default');
  }
}
function getUpscaler() {
  const v = state.settings.upscaler;
  if (v && v !== 'default') return v;
  if (v === 'default') return 'default';
  return hw().hasRtx ? 'dlss' : 'fsr';
}
function getUpscalerMode() {
  const mode = state.settings.upscaler_mode || 'default';
  if (mode === 'quality' && String(state.options.upscaler_scale) === '0.77') return 'ultra quality';
  return mode;
}
function applyUpscalerMode(v) {
  if (v === 'ultra quality') {
    setSettingRaw('upscaler_mode', 'quality');
    setOptionRaw('upscaler_scale', '0.77');
  } else {
    setSettingRaw('upscaler_mode', v);
    setOptionRaw('upscaler_scale', 'default');
  }
}
function getSharpening() {
  const v = state.settings.upscaler_sharpening;
  return v === undefined || v === '' ? 'default' : v;
}
function readFrameGen() {
  const x = state.options.xess_fg;
  if (['2', '3', '4'].includes(x)) return `xess${x}x`;
  const fac = state.settings.frame_generation;
  const gen = state.settings.frame_generator;
  if (fac && fac !== 'off' && fac !== 'default' && gen && gen !== 'default' && ['dlss', 'fsr', 'mvfg', 'xess'].includes(gen)) {
    return `${gen}${fac}`;
  }
  return 'off';
}
function applyFrameGen(choice) {
  if (choice.startsWith('xess')) {
    const n = choice.slice(4, 5);
    setOptionRaw('xess_fg', n);
    setSettingRaw('frame_generation', 'off');
    if (!state.settings.frame_generator || state.settings.frame_generator === 'default') setSettingRaw('frame_generator', 'fsr');
  } else if (choice === 'off') {
    setOptionRaw('xess_fg', 'off');
    setSettingRaw('frame_generation', 'off');
    if (!state.settings.frame_generator) setSettingRaw('frame_generator', 'fsr');
  } else {
    const m = /^(dlss|fsr|mvfg)(\d)x$/.exec(choice);
    if (m) {
      setOptionRaw('xess_fg', 'off');
      setSettingRaw('frame_generator', m[1]);
      setSettingRaw('frame_generation', `${m[2]}x`);
    }
  }
}
function getLowLatency() {
  const al = state.settings.antilag2;
  const rx = state.settings.reflex;
  if (al === 'on' || al === '1') return 'antilag2';
  if (rx === 'boost') return 'boost';
  if (rx === 'on' || rx === '1') return 'reflex';
  if (al === 'off' || al === '0' || rx === 'off' || rx === '0') return 'off';
  if (hw().hasNvidia) return 'reflex';
  if (hw().hasAmd) return 'antilag2';
  return 'off';
}
function applyLowLatency(v) {
  setOptionRaw('antilag2', 'menu');
  setSettingRaw('antilag2', v === 'antilag2' ? 'on' : 'off');
  setSettingRaw('reflex', v === 'reflex' ? 'on' : v === 'boost' ? 'boost' : 'off');
}
function getPipelinesAll() {
  const p = state.options.pipelines_all;
  if (p === 'on' || p === 'off') return p;
  return state.options.pipeline_hold === 'all' ? 'on' : 'off';
}
function applyPipelinesAll(v) {
  setOptionRaw('pipelines_all', v);
  setOptionRaw('pipeline_hold', v === 'on' ? 'all' : 'drawn');
}
function getAnisotropy() { return opt('anisotropy', 'default') === '16'; }
function applyAnisotropy(on) { setOptionRaw('anisotropy', on ? '16' : 'default'); }
function getAmdTextureDistance() { return opt('amd_texture_distance', 'off') === 'on'; }
function applyAmdTextureDistance(on) {
  setOptionRaw('amd_texture_distance', on ? 'on' : 'off');
  if (on) {
    if (!state.settings.texture_distance_all || state.settings.texture_distance_all === 'default') setSettingRaw('texture_distance_all', '1.5');
  } else if (state.settings.texture_distance_all === '1.5') {
    setSettingRaw('texture_distance_all', 'default');
  }
}
function getQualityUltra() { return pref('quality_ultra', 'off') === 'on'; }
function applyQualityUltra(on) {
  setPrefRaw('quality_ultra', on ? 'on' : 'off');
  for (const key of ULTRA_SETTING_KEYS) {
    if (!maps.settingByKey[key]) continue;
    if (on) state.settings[key] = 'ultra';
    else if (state.settings[key] === 'ultra') state.settings[key] = 'default';
  }
}

function initDerived() {
  const o = state.options;
  const s = state.settings;
  // Definições: valores padrão para chaves que faltam nos arquivos.
  for (const def of state.engineDefs) {
    if (!(def.key in o)) o[def.key] = def.choices.includes('default') ? 'default' : def.choices[0];
  }
  for (const def of state.runtimeDefs) {
    if (!(def.key in o)) o[def.key] = RUNTIME_DEFAULTS[def.key] ?? (def.choices.includes('default') ? 'default' : def.choices[0]);
  }
  for (const def of state.settingsDefs) {
    if (!(def.key in s) && def.choices.includes('default')) s[def.key] = 'default';
  }
  for (const pack of state.storePacks) {
    if (!(pack.key in o)) o[pack.key] = 'off';
  }
  if (!('store_owned' in o)) o.store_owned = '';
  o.store_owned = String(o.store_owned || '').toUpperCase();
  for (const [k, v] of Object.entries(NEW_OPTION_DEFAULTS)) {
    if (!(k in o)) o[k] = v;
  }
  if (!o.window_mode || o.window_mode === 'default') {
    o.window_mode = s.borderless === 'on' ? 'borderless' : 'windowed';
  }
  if (!['windowed', 'borderless', 'fullscreen'].includes(o.window_mode)) o.window_mode = 'windowed';
  if (!['on', 'off'].includes(o.screen_size)) o.screen_size = 'on';
  if (!['default', 'ngx', 'streamline'].includes(o.fg_backend)) o.fg_backend = 'ngx';
  if (!['newest', '310.5.3', '3.7.20'].includes(o.dlss_version)) o.dlss_version = 'newest';
  if (!['on', 'off'].includes(o.amd_texture_distance)) o.amd_texture_distance = 'off';
  if (!['auto', 'on', 'off'].includes(o.audio_lock)) o.audio_lock = 'auto';
  if (!['on', 'off'].includes(o.weather_fix)) o.weather_fix = 'off';
  if (!['on', 'off'].includes(o.priority)) o.priority = 'on';
  if (!['on', 'off'].includes(o.mmcss)) o.mmcss = 'on';
  if (!['on', 'off'].includes(o.sdl_pads)) o.sdl_pads = 'off';
  if (!['on', 'off'].includes(o.rt_omm)) o.rt_omm = 'off';
  if (!['on', 'off'].includes(o.pipelines_all)) o.pipelines_all = o.pipeline_hold === 'all' ? 'on' : 'off';
  if (o.upscaler_scale === undefined) o.upscaler_scale = 'default';
  if (!('console' in state)) state.console = 'x';
  if (!state.bindings) state.bindings = {};
  for (const [name] of state.bindingNames) {
    if (!(name in state.bindings)) state.bindings[name] = '';
  }
  // settings centrais do jogo
  const core = {
    language: s.language || 'default',
    resolution: s.resolution || 'default',
    frame_rate: (() => { const r = getFrameRate(); return [30, 40, 60, 120, 240].includes(r) ? String(r) : 'default'; })(),
    upscaler: getUpscaler(),
    upscaler_mode: getUpscalerMode() === 'ultra quality' ? 'quality' : getUpscalerMode(),
    upscaler_sharpening: getSharpening(),
    texture_detail: s.texture_detail || 'default',
    motion_blur: s.motion_blur || 'default',
    first_person: s.first_person || 'default',
    darner_mouse: s.darner_mouse || 'off',
    borderless: o.window_mode === 'borderless' ? 'on' : (s.borderless || 'off'),
  };
  for (const [k, v] of Object.entries(core)) {
    if (!(k in s)) s[k] = v;
  }
  // Normaliza geração de quadros e baixa latência no estado (sem marcar sujo).
  applyFrameGen(readFrameGen());
  applyLowLatency(getLowLatency());
  if (!state.prefs || Object.keys(state.prefs).length === 0) state.prefs = {};
}

function preparePayload() {
  const o = state.options;
  const s = state.settings;
  // display_size / screen_size
  const screenOn = o.screen_size !== 'off';
  o.display_size = screenOn && hw().screenW > 0 && hw().screenH > 0 ? `${hw().screenW}x${hw().screenH}` : '';
  // janela
  if (['windowed', 'borderless', 'fullscreen'].includes(o.window_mode)) {
    s.borderless = o.window_mode === 'borderless' ? 'on' : 'off';
  }
  // pipelines
  if (!['on', 'off'].includes(o.pipelines_all)) o.pipelines_all = o.pipeline_hold === 'all' ? 'on' : 'off';
  // modo do upscaler
  if (getUpscalerMode() === 'ultra quality') {
    s.upscaler_mode = 'quality';
    o.upscaler_scale = '0.77';
  } else if (s.upscaler_mode) {
    o.upscaler_scale = 'default';
  }
  // Preenche chaves centrais que porventura faltem.
  const r = getFrameRate();
  if (!s.language) s.language = 'default';
  if (!s.resolution) s.resolution = 'default';
  if (!s.frame_rate) s.frame_rate = [30, 40, 60, 120, 240].includes(r) ? String(r) : 'default';
  if (!s.upscaler) s.upscaler = getUpscaler();
  if (!s.upscaler_mode) s.upscaler_mode = 'default';
  if (!s.upscaler_sharpening) s.upscaler_sharpening = 'default';
  if (!s.frame_generation) s.frame_generation = 'off';
  if (!s.frame_generator) s.frame_generator = 'fsr';
  if (!s.antilag2) s.antilag2 = 'off';
  if (!s.reflex) s.reflex = 'off';
  if (!s.texture_detail) s.texture_detail = 'default';
  if (!s.motion_blur) s.motion_blur = 'default';
  if (!s.first_person) s.first_person = 'default';
  if (!s.darner_mouse) s.darner_mouse = 'off';
  if (!o.antilag2) o.antilag2 = 'menu';
  // Nada de valores com quebra de linha.
  for (const map of [o, s, state.bindings, state.prefs]) {
    for (const [k, v] of Object.entries(map)) {
      if (typeof v === 'string') map[k] = v.replace(/[\r\n]+/g, ' ').trimEnd();
    }
  }
  return {
    options: { ...o },
    settings: { ...s },
    bindings: { ...state.bindings },
    prefs: { ...state.prefs },
    console: state.console,
    gameDir: (state.gameDir || '').trim(),
  };
}

function markDirty() {
  dirty = true;
  dirtyEpoch += 1;
  updateFooter();
  lastProfile = '';
  scheduleSave();
}
function scheduleSave() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => { saveNow(false); }, 550);
}
function mutate(fn) {
  fn();
  markDirty();
}

async function saveNow(showToast = false) {
  clearTimeout(saveTimer);
  saveTimer = null;
  if (savingPromise) {
    const ok = await savingPromise;
    if (!ok) return false;
    if (dirty) return saveNow(showToast);
    return true;
  }
  const epoch = dirtyEpoch;
  const run = (async () => {
    try {
      const payload = preparePayload();
      const boot = await invoke('save_all', { payload });
      const keep = { hardware: state.hardware, root: state.root, settingsDefs: state.settingsDefs, engineDefs: state.engineDefs, runtimeDefs: state.runtimeDefs, storePacks: state.storePacks, bindingNames: state.bindingNames };
      if (dirtyEpoch === epoch) {
        state = boot;
        Object.assign(state, keep);
        initDerived();
        dirty = false;
      } else {
        state.paths = boot.paths;
        state.status = boot.status;
        state.mods = boot.mods;
        dirty = true;
      }

      if (showToast) toast('Configuração salva.', 'ok');
      return true;
    } catch (e) {
      const msg = typeof e === 'string' ? e : (e && e.message ? e.message : String(e));
      toast(t('Não foi possível salvar: ') + msg, 'err');
      return false;
    }
  })();
  savingPromise = run;
  updateFooter();
  let ok = false;
  try {
    ok = await run;
  } finally {
    if (savingPromise === run) {
      savingPromise = null;
      updateFooter();
    }
  }
  if (ok && dirty) scheduleSave();
  return ok;
}

// ---------- Shell ----------
function bootDOM() {
  const app = document.getElementById('app');
  clear(app);
  const brand = h('button', { class: 'brand', onclick: () => setPage('overview'), 'aria-label': 'Sanjake, início' },
    h('span', { class: 'brand-mark', html: ICONS.mark }), 'SANJAKE');
  const titlebar = h('header', { class: 'titlebar', 'data-tauri-drag-region': true },
    brand, h('nav', { class: 'nav', id: 'nav', 'aria-label': 'Navegação principal' }),
    h('div', { class: 'win-controls' },
      cycleControl(['pt-BR', 'en'], ['Português (BR)', 'English'], locale, value => {
        setLocale(value);
        bootDOM();
        setPage(currentPage);
        document.querySelector('.language').focus();
      }, { name: 'Idioma do launcher', compact: true }),
      h('button', { class: 'win-btn', title: 'Minimizar', 'aria-label': 'Minimizar', html: ICONS.min, onclick: () => { try { getWindow().minimize(); } catch {} } }),
      h('button', { class: 'win-btn', title: 'Maximizar ou restaurar', 'aria-label': 'Maximizar', html: ICONS.max, onclick: () => { try { getWindow().toggleMaximize(); } catch {} } }),
      h('button', { class: 'win-btn close', title: 'Fechar', 'aria-label': 'Fechar', html: ICONS.close, onclick: () => { try { getWindow().close(); } catch {} } }),
    ),
  );
  const viewport = h('main', { class: 'viewport', id: 'viewport' }, h('div', { class: 'page', id: 'pageContent' }));
  const footer = h('footer', { class: 'footer' },
    h('div', { class: 'footer-status' },
      h('div', { class: 'footer-line', id: 'footerLine' }, h('span', { class: 'dot', id: 'footerDot' }), h('span', { id: 'statusText' }, 'Carregando...')),
      h('div', { class: 'footer-folder', id: 'folderLine' }, ''),
    ),
    h('button', { class: 'btn', id: 'btnSave', onclick: () => saveNow(true) }, icon('save'), 'Salvar'),
    h('button', { class: 'btn primary btn-lg', id: 'btnPlay', onclick: playGame }, icon('play'), 'Jogar'),
  );
  const workspace = h('div', { class: 'workspace' }, titlebar, viewport, footer);
  app.append(h('div', { class: 'app' }, workspace));
  // modal + toast roots fora do grid
  document.getElementById('toastRoot')?.remove();
  document.getElementById('modalRoot')?.remove();
  document.body.append(h('div', { id: 'modalRoot' }), h('div', { id: 'toastRoot', class: 'toast-root', 'aria-live': 'polite' }));

  const nav = document.getElementById('nav');
  for (const [id, label, ico] of NAV) {
    const btn = h('button', { class: 'nav-item', dataset: { page: id }, onclick: () => setPage(id) }, icon(ico), h('span', null, label));
    nav.append(btn);
  }

}

function setPage(id) {
  currentPage = id;
  pageSearch = '';
  document.querySelectorAll('.nav-item').forEach((b) => {
    const active = b.dataset.page === (SETTINGS.some(([key]) => key === id) ? 'game' : id);
    b.classList.toggle('active', active);
    if (active) b.setAttribute('aria-current', 'page'); else b.removeAttribute('aria-current');
  });
  document.querySelector('.workspace').classList.toggle('home', id === 'overview');
  document.getElementById('viewport').scrollTop = 0;
  renderPage();
}

function updateFooter() {
  if (!state) return;
  const statusEl = document.getElementById('statusText');
  const dot = document.getElementById('footerDot');
  const folder = document.getElementById('folderLine');
  if (!statusEl) return;
  const ok = isReady();
  let text, dotCls;
  if (savingPromise) { text = 'Salvando...'; dotCls = 'warn'; }
  else if (dirty) { text = 'Alterações não salvas'; dotCls = 'warn'; }
  else if (gameRunning) { text = 'Jogo em execução'; dotCls = 'ok'; }
  else if (ok) { text = 'Jogo localizado'; dotCls = 'ok'; }
  else { text = state.status?.sanjakeExe ? 'Escolha a pasta do jogo' : 'Instalação incompleta'; dotCls = 'bad'; }
  statusEl.textContent = t(text);
  dot.className = 'dot ' + dotCls;
  const up = getUpscaler();
  const mode = t(labelFor('upscaler_mode', getUpscalerMode())).split(' (')[0];
  const fg = readFrameGen();
  const resolution = getSetting('resolution', 'default');
  const parts = [consoleLabel(state.console), t(labelFor('resolution', resolution)),
    up === 'off' ? tr('Upscaling do jogo', 'Game upscaling') : (up === 'default' ? 'Auto' : up.toUpperCase()) + ' · ' + mode];
  if (fg !== 'off') parts.push('Frame Gen ' + (SPECIAL_LABELS.frame_gen_ui[fg] || fg).split(' (')[0]);
  folder.textContent = parts.join('  •  ');
  folder.title = state.gameDir || '';
}

function updatePlayButton() {
  const btn = document.getElementById('btnPlay');
  if (!btn) return;
  clear(btn);
  if (gameRunning) {
    btn.className = 'btn danger btn-lg';
    btn.append(icon('stop'), t('Encerrar'));
    btn.title = t('Fecha o jogo aberto (o progresso não salvo se perde)');
  } else {
    btn.className = 'btn primary btn-lg';
    btn.append(icon(isReady() ? 'play' : 'folder'), t(isReady() ? 'Jogar' : 'Ver pendência'));
    btn.title = t(isReady() ? 'Abrir o jogo' : 'Ver o que falta para jogar');
  }
}

function isReady() {
  return !!(state.gameDir && state.status && state.status.gameExeState === 'ok' && state.status.sanjakeExe);
}

// ---------- Controls ----------
function spacer() { return h('div'); }

function modeLabel(value) {
  const label = t(labelFor('upscaler_mode', value));
  const [width, height] = getSetting('resolution', 'default').split('x').map(Number);
  const scales = { default: 0.5, native: 1, 'ultra quality': 0.77, quality: 2 / 3, balanced: 0.58, performance: 0.5, 'ultra performance': 1 / 3 };
  const scale = Math.fround(scales[value]);
  if (!width || !height || !scale) return label;
  // Match dlss::render_size, including the output grid limit.
  const side = n => 16 * Math.max(1, Math.min(Math.floor(n / 16), Math.round(n * scale / 16)));
  return label.split(' (')[0] + ' · ' + side(width) + ' × ' + side(height);
}

function selectControl(key, values, current, onChange) {
  const all = values.includes(current) ? values : [current, ...values];
  const labels = key === 'upscaler_mode' ? modeLabel : all.map(v => labelFor(key, v, values));
  return cycleControl(all, labels, current, value => {
    onChange(value);
    if (key === 'resolution') {
      document.querySelector('[data-key="upscaler_mode"] .cycle')?.dispatchEvent(new Event('refresh'));
    }
  });
}

function cycleControl(values, labels, current, onChange, { name, disabled, compact } = {}) {
  const count = values.length;
  let index = Math.max(0, values.indexOf(current));
  const label = h('span', { class: 'cycle-label' });
  const track = h('span', { class: 'cycle-track', 'aria-hidden': 'true', hidden: count < 2 });
  const segments = Math.min(count, 20);
  for (let i = 0; i < segments; i++) track.append(h('i'));
  const arrow = direction => h('span', {
    class: direction < 0 ? 'cycle-prev' : 'cycle-next', 'aria-hidden': 'true',
    onclick: () => choose(index + direction),
  });
  const control = h('div', {
    class: 'cycle' + (compact ? ' language' : ''), role: 'spinbutton',
    'aria-label': name, 'aria-valuemin': 1, 'aria-valuemax': count,
  }, arrow(-1), h('span', { class: 'cycle-center' }, label, track), arrow(1));
  function refresh() {
    label.textContent = typeof labels === 'function' ? labels(values[index]) : t(labels[index]);
    control.title = label.textContent + ' (' + (index + 1) + '/' + count + ')';
    control.setAttribute('aria-valuenow', index + 1);
    control.setAttribute('aria-valuetext', label.textContent);
    const active = count > segments ? Math.round(index * (segments - 1) / (count - 1)) : index;
    Array.from(track.children).forEach((dot, i) => dot.classList.toggle('on', i === active));
  }
  function choose(next) {
    if (control.getAttribute('aria-disabled') === 'true') return;
    next = (next + count) % count;
    if (next === index) return;
    index = next;
    refresh();
    onChange(values[index]);
  }
  control.tabIndex = disabled || count < 2 ? -1 : 0;
  if (control.tabIndex < 0) control.setAttribute('aria-disabled', 'true');
  control.addEventListener('refresh', refresh);
  control.addEventListener('keydown', e => {
    const keys = { ArrowLeft: index - 1, ArrowDown: index - 1, ArrowRight: index + 1, ArrowUp: index + 1, Home: 0, End: count - 1 };
    if (!Object.hasOwn(keys, e.key)) return;
    e.preventDefault();
    choose(keys[e.key]);
  });
  track.addEventListener('click', e => {
    const box = track.getBoundingClientRect();
    choose(Math.min(count - 1, Math.floor((e.clientX - box.left) * count / box.width)));
  });
  refresh();
  return control;
}

function toggleControl(checked, onChange, onLabel = 'Ligado', offLabel = 'Desligado') {
  const btn = h('button', { type: 'button', class: 'switch' + (checked ? ' on' : ''), role: 'switch', 'aria-checked': checked ? 'true' : 'false', 'aria-label': checked ? onLabel : offLabel });
  const txt = h('span', { class: 'switch-state' }, checked ? onLabel : offLabel);
  btn.addEventListener('click', () => {
    const next = !btn.classList.contains('on');
    const result = onChange(next);
    if (result instanceof Promise) {
      btn.disabled = true;
      result.finally(() => { btn.disabled = false; });
      return;
    }
    btn.classList.toggle('on', next);
    btn.setAttribute('aria-checked', String(next));
    txt.textContent = t(next ? onLabel : offLabel);
  });
  return h('span', { class: 'switch-wrap' }, txt, btn);
}

function isBinaryChoices(choices) {
  const s = new Set(choices);
  return (s.size === 2 && (s.has('on') && s.has('off') || s.has('0') && s.has('1'))) || (s.has('off') && s.has('on') && choices.length === 2);
}

function isNumericSteps(choices) {
  const nums = choices.filter((c) => /^[-+]?\d+(\.\d+)?$/.test(c));
  const others = choices.length - nums.length;
  return nums.length >= 4 && others <= 1 && new Set(nums).size === nums.length;
}

function sliderControl(key, choices, current, onChange, defaultChoice) {
  const steps = choices.filter((c) => /^[-+]?\d+(\.\d+)?$/.test(c));
  const defVal = choices.includes('default') ? 'default' : (defaultChoice !== undefined ? defaultChoice : null);
  const hasDefault = defVal !== null;
  const wrap = h('div', { class: 'slider-wrap' });
  const valueText = h('span', { class: 'slider-value' }, labelFor(key, current, choices));
  const range = h('input', { type: 'range', min: 0, max: steps.length - 1, step: 1, 'aria-label': optionLabel(key) || key });
  let idx = steps.indexOf(current);
  if (idx < 0) idx = Math.max(0, Math.floor(steps.length / 2));
  range.value = String(idx);
  let defBtn = null;
  const showDefault = (visible) => {
    if (defBtn) defBtn.style.visibility = visible ? 'visible' : 'hidden';
  };
  const apply = (i) => {
    const v = steps[i];
    valueText.textContent = t(labelFor(key, v, choices));
    showDefault(v !== defVal);
    onChange(v);
  };
  range.addEventListener('input', () => apply(Number(range.value)));
  wrap.append(valueText, range);
  if (hasDefault) {
    defBtn = h('button', {
      type: 'button', class: 'btn-mini', title: 'Voltar ao padrão',
      onclick: () => {
        if (defVal !== 'default' && steps.includes(defVal)) range.value = String(steps.indexOf(defVal));
        valueText.textContent = t(defVal === 'default' ? 'Padrão' : labelFor(key, defVal, choices));
        showDefault(false);
        onChange(defVal);
      },
    }, 'Padrão');
    if (current === defVal) defBtn.style.visibility = 'hidden';
    wrap.append(defBtn);
  }
  return wrap;
}

function choiceControl(defKey, choices, current, onChange, compact, defaultChoice) {
  if (isBinaryChoices(choices)) {
    const onVal = choices.includes('on') ? 'on' : '1';
    const offVal = choices.includes('off') ? 'off' : '0';
    const isOn = current === onVal;
    return toggleControl(isOn, (v) => onChange(v ? onVal : offVal));
  }
  if (isNumericSteps(choices)) {
    return sliderControl(defKey, choices, current, onChange, defaultChoice);
  }
  return selectControl(defKey, choices, current, onChange);
}

function rowNode({ key, label, hint, control, compact = false, disabled = false, searchKey }) {
  const left = h('div', { class: 'row-text' },
    h('div', { class: 'row-label' }, label),
    hint ? h('div', { class: 'row-hint' }, hint) : null,
  );
  const row = h('div', { class: 'row' + (compact ? ' compact' : '') + (disabled ? ' disabled' : '') },
    left,
    h('div', { class: 'row-control' + (compact ? '' : (control && control.dataset && control.dataset.wide ? ' wide' : '')) }, control),
  );
  row.dataset.key = key || '';
  for (const field of row.querySelectorAll('input, [role="switch"], [role="spinbutton"]')) {
    field.setAttribute('aria-label', t(label));
    if (disabled && 'disabled' in field) field.disabled = true;
    if (disabled && field.classList.contains('cycle')) {
      field.tabIndex = -1;
      field.setAttribute('aria-disabled', 'true');
    }
  }
  row.dataset.search = `${searchKey || key || ''} ${t(label || '')} ${t(hint || '')}`.toLowerCase();
  return row;
}

function defRow(def, kind) {
  const isSettings = kind === 'settings';
  const fallback = kind === 'runtime' ? (RUNTIME_DEFAULTS[def.key] ?? def.choices[0]) : (def.choices.includes('default') ? 'default' : def.choices[0]);
  const current = isSettings ? (state.settings[def.key] ?? 'default') : (state.options[def.key] ?? fallback);
  if (def.key === 'card_budget') {
    const saved = current === 'default' ? '' : current;
    const control = h('input', {
      class: 'input', type: 'number', min: '512', max: '4294967295', step: '1',
      placeholder: t('Padrão'), value: saved, 'aria-label': t(def.label) + ' (MB)',
    });
    control.addEventListener('change', () => {
      if (!control.reportValidity() || !/^[0-9]*$/.test(control.value)) {
        control.value = opt(def.key, 'default') === 'default' ? '' : state.options[def.key];
        return;
      }
      mutate(() => setOptionRaw(def.key, control.value || 'default'));
    });
    return rowNode({ key: def.key, label: def.label, hint: def.hint, control, searchKey: def.key });
  }
  const choices = def.key === 'fsr_version' && !(state.status && state.status.fsrModified)
    ? def.choices.filter((c) => c !== 'modified')
    : [...def.choices];
  if (!choices.includes(current)) choices.push(current);
  const defaultChoice = isSettings ? 'default' : (def.choices.includes('default') ? 'default' : fallback);
  const control = choiceControl(def.key, choices, current, (v) => {
    if (!isSettings && def.key === 'fsr_version') {
      if (v !== 'modified') {
        lastStandardFsr = v;
        fsrModChoice = 'off';
      } else {
        if (current !== 'modified') lastStandardFsr = current;
        if (state.status && state.status.fsrModified) fsrModChoice = state.status.fsrModifiedVersion || fsrModChoice;
      }
      mutate(() => setOptionRaw(def.key, v));
      if (v === 'modified') toast(tr('FSR modificado selecionado e em uso. FSR padrão desativado.', 'Modified FSR selected and in use. Standard FSR disabled.'), 'ok');
      else if (current === 'modified') toast(tr('FSR modificado desativado. FSR padrão reativado.', 'Modified FSR disabled. Standard FSR restored.'), 'ok');
      if (currentPage === 'image') renderPage();
      return;
    }
    mutate(() => { if (isSettings) setSettingRaw(def.key, v); else setOptionRaw(def.key, v); });
  }, false, defaultChoice);
  return rowNode({ key: def.key, label: def.label, hint: def.hint, control, searchKey: def.key });
}

function customRow({ key, label, hint, control, compact = false, disabled = false }) {
  return rowNode({ key, label, hint, control, compact, disabled });
}

function sectionTitle(title, note) {
  return h('div', { class: 'section-head' }, h('div', null, h('h2', { class: 'section-title' }, title), note ? h('p', { class: 'section-note' }, note) : null));
}

function searchBox(placeholder = 'Filtrar opções...') {
  const input = h('input', { type: 'search', placeholder, 'aria-label': placeholder, value: pageSearch });
  input.addEventListener('input', () => {
    pageSearch = input.value.trim().toLowerCase();
    filterRows();
  });
  return h('div', { class: 'page-search' }, h('span', { html: ICONS.search }), input);
}
function filterRows() {
  const content = document.getElementById('pageContent');
  if (!content) return;
  content.querySelectorAll('.row').forEach((row) => {
    const hay = row.dataset.search || '';
    row.style.display = !pageSearch || hay.includes(pageSearch) ? '' : 'none';
  });
}

function banner(text, kind = '') {
  return h('div', { class: 'banner' + (kind ? ' ' + kind : '') }, h('span', { class: 'bi', html: kind === 'warn' ? ICONS.warn : ICONS.info }), h('span', null, text));
}

function textInput({ value, onChange, placeholder, mono = false, wide = false, key, upper = false }) {
  const inp = h('input', { class: 'input' + (mono ? ' mono' : '') + (wide ? ' wide' : ''), type: 'text', value: value || '', placeholder: placeholder || '' });
  inp.addEventListener('change', () => {
    let v = inp.value.trim();
    if (upper) v = v.toUpperCase();
    inp.classList.remove('invalid');
    onChange(v);
  });
  return inp;
}

function folderInput(value, placeholder, onPick, onType) {
  const inp = h('input', { class: 'input mono wide', type: 'text', value: value || '', placeholder: placeholder || '' });
  inp.addEventListener('change', () => onType(inp.value.trim()));
  const btn = h('button', { type: 'button', class: 'btn', onclick: onPick }, icon('folder'), 'Procurar');
  return h('div', { class: 'field-stack' }, inp, btn);
}

// ---------- Pages ----------
function renderPage() {
  const content = document.getElementById('pageContent');
  clear(content);
  pageSearch = '';
  if (SETTINGS.some(([id]) => id === currentPage)) {
    content.append(h('nav', { class: 'tabs', 'aria-label': 'Categorias de ajustes' },
      SETTINGS.map(([id, name]) => h('button', { onclick: () => setPage(id), 'aria-current': id === currentPage ? 'page' : null }, name))));
  }
  if (currentPage === 'overview') renderOverview(content);
  else if (currentPage === 'profiles') renderProfiles(content);
  else if (currentPage === 'game') renderGame(content);
  else if (currentPage === 'image') renderImage(content);
  else if (currentPage === 'quality') renderQuality(content);
  else if (currentPage === 'world') renderWorld(content);
  else if (currentPage === 'memory') renderMemory(content);
  else if (currentPage === 'gpu') renderGpu(content);
  else if (currentPage === 'shaders') renderShaders(content);
  else if (currentPage === 'controls') renderControls(content);
  else renderTools(content);
  updatePlayButton();
  updateFooter();
}

function updateInstalledText() {
  return tr('Instalada: v', 'Installed: v') + (updateVersion || state?.version || '?') + '. ';
}

function updateStatusText() {
  switch (updateCheck) {
    case 'checking':
      return tr('Procurando uma versão mais nova...', 'Looking for a newer version...');
    case 'latest':
      return tr('Esta é a versão mais nova.', 'This is the newest version.');
    case 'new':
      if (!updateRelease) return '';
      return tr('Saiu a v', 'v') + updateRelease.version + (updateRelease.isTest ? tr(' (versão de teste)', ' (test build)') : '')
        + tr(': Atualizar baixa do GitHub, confere e instala por cima desta pasta (os saves, as configurações, o cache e as DLLs ficam).',
          ': Update downloads it from GitHub, checks it and installs it over this folder (your saves, settings, cache and the DLLs stay).');
    case 'failed':
      return tr('Não foi possível acessar o GitHub (', 'Could not reach GitHub (') + updateError + ').';
    default:
      return '';
  }
}

async function startUpdateCheck() {
  if (updateCheck === 'checking' || updateBusy) return;
  updateCheck = 'checking';
  updateError = '';
  if (currentPage === 'tools' || currentPage === 'overview') renderPage();
  try {
    const info = await invoke('check_update', { allowTests: pref('update_tests', 'off') === 'on' });
    updateVersion = info.currentVersion || updateVersion;
    updatePackaged = !!info.packaged;
    state.version = updateVersion;
    state.packaged = updatePackaged;
    if (info.updateAvailable && info.latestTag) {
      updateCheck = 'new';
      updateRelease = {
        tag: info.latestTag,
        version: info.latestVersion || info.latestTag,
        isTest: !!info.isTest,
        notesUrl: info.notesUrl || '',
      };
    } else {
      updateCheck = 'latest';
      updateRelease = null;
    }
  } catch (e) {
    updateCheck = 'failed';
    updateError = typeof e === 'string' ? e : e.message || String(e);
    updateRelease = null;
  }
  if (currentPage === 'tools' || currentPage === 'overview') renderPage();
}

function openUpdateNotes() {
  if (!updateRelease || !updateRelease.notesUrl) return;
  invoke('open_url', { url: updateRelease.notesUrl }).catch((e) => toast(typeof e === 'string' ? e : e.message || String(e), 'err'));
}

async function askUpdateInstall(rel) {
  const target = rel || updateRelease;
  if (!target) return;
  if (!updatePackaged) {
    await confirmModal({
      title: tr('Instalação a partir do código-fonte', 'Running from source'),
      message: tr('As atualizações se instalam numa pasta de release (do zip); esta roda a partir do código-fonte. Baixe o zip da release e jogue a partir dele para receber atualizações.',
        'Updates install into a release folder (from the zip); this one runs from a source tree. Download the release zip and play from that folder to receive updates.'),
      confirmLabel: 'OK',
      cancelHidden: true,
    });
    return;
  }
  const message = tr('Atualizar o SANJAKE da v', 'Update SANJAKE from v') + (updateVersion || state?.version || '?')
    + tr(' para a v', ' to v') + target.version
    + tr('? O zip vem das Releases deste projeto no GitHub e é conferido pelo SHA-256 publicado antes de qualquer arquivo ser trocado. Os seus saves, configurações, cache de shaders e as DLLs do DirectX/FSR ficam.',
      '? The zip comes from this project\'s GitHub Releases and is checked against its published SHA-256 before anything is replaced. Your saves, settings, shader cache and DirectX/FSR DLLs stay.');
  const ok = await confirmModal({
    title: tr('Atualizar o SANJAKE?', 'Update SANJAKE?'),
    message,
    confirmLabel: tr('Atualizar', 'Update'),
    cancelLabel: tr('Cancelar', 'Cancel'),
  });
  if (ok) await installUpdateNow(target);
}

async function installUpdateNow(rel) {
  if (updateBusy || !rel) return;
  updateBusy = true;
  if (currentPage === 'tools' || currentPage === 'overview') renderPage();
  try {
    const installed = await invoke('install_update', { tag: rel.tag });
    updateVersion = installed;
    updatePackaged = true;
    updateBusy = false;
    updateCheck = 'latest';
    updateRelease = null;
    state.version = installed;
    state.packaged = true;
    const restart = await confirmModal({
      title: tr('Atualização instalada', 'Update installed'),
      message: tr('O SANJAKE agora está na v', 'SANJAKE is now v') + installed
        + tr('. O launcher vai abrir de novo para usar a nova versão.', '. The launcher will open again to use the new version.'),
      confirmLabel: tr('Reiniciar agora', 'Restart now'),
      cancelLabel: tr('Depois', 'Later'),
    });
    if (restart) {
      try {
        await invoke('relaunch_launcher');
        setTimeout(() => { try { getWindow().close(); } catch {} }, 600);
      } catch (e) {
        toast(typeof e === 'string' ? e : e.message || String(e), 'err');
      }
    }
  } catch (e) {
    updateBusy = false;
    updateCheck = 'new';
    updateRelease = rel;
    await confirmModal({
      title: tr('A atualização não foi instalada', 'The update was not installed'),
      message: typeof e === 'string' ? e : (e && e.message ? e.message : String(e)),
      confirmLabel: 'OK',
      cancelHidden: true,
    });
  } finally {
    updateBusy = false;
    if (currentPage === 'tools' || currentPage === 'overview') renderPage();
  }
}

function updatesSection() {
  const sec = h('section', { class: 'section' });
  const isNew = updateCheck === 'new' && updateRelease;
  const label = updateBusy
    ? tr('Baixando...', 'Downloading...')
    : isNew
      ? tr('Atualizar para v', 'Update to v') + updateRelease.version
      : tr('Procurar agora', 'Check now');
  const actions = [h('button', {
    type: 'button', class: 'btn' + (isNew ? ' primary' : ''),
    disabled: updateBusy || updateCheck === 'checking',
    onclick: () => { if (updateCheck === 'new' && updateRelease) askUpdateInstall(); else startUpdateCheck(); },
  }, label)];
  if (isNew && updateRelease.notesUrl) {
    actions.push(h('button', { type: 'button', class: 'btn', onclick: openUpdateNotes }, tr('Ver notas da versão', 'Release notes')));
  }
  const card = h('div', { class: 'tool-card wide', style: 'margin-bottom:10px' },
    h('div', { class: 'tool-title' }, tr('Atualizações', 'Updates')),
    h('div', { class: 'tool-note' }, updateInstalledText() + updateStatusText()),
  );
  if (!updatePackaged) {
    card.append(h('div', { class: 'tool-note' }, tr('As atualizações se instalam numa pasta de release (do zip); esta roda a partir do código-fonte.',
      'Updates install into a release folder (from the zip); this one runs from a source tree.')));
  }
  if (updateBusy) card.append(h('div', { class: 'tool-note' }, tr('Baixando e instalando a atualização...', 'Downloading and installing the update...')));
  card.append(h('div', { class: 'tool-actions' }, actions));
  sec.append(card);
  sec.append(customRow({
    key: 'update_tests',
    label: tr('Versões de teste', 'Test builds'),
    hint: tr('Também oferece as versões de teste (pré-releases) como atualização, para experimentar correções antes de saírem. Podem ter problemas novos: conte o que viu numa issue. Desligado, espera a próxima versão normal.',
      'Also offers test builds (pre-releases) as updates, to try fixes before they ship. They can have new problems: say what you see in an issue. Turning it off waits for the next release.'),
    control: toggleControl(pref('update_tests', 'off') === 'on', (v) => {
      mutate(() => setPrefRaw('update_tests', v ? 'on' : 'off'));
      if (!updateBusy) startUpdateCheck();
    }),
  }));
  return sec;
}

function renderOverview(content) {
  const ready = isReady();
  const missing = !state.status?.sanjakeExe;
  const title = gameRunning ? 'Jogo em andamento' : missing ? 'Instalação incompleta' : ready ? 'Tudo pronto para jogar' : 'Onde está o jogo?';
  const note = gameRunning ? 'Volte à janela do jogo para continuar.' : missing
    ? 'Falta o arquivo sanjake.exe na pasta bin. Restaure os arquivos da instalação antes de jogar.'
    : ready ? 'Use os ajustes atuais ou veja a sugestão para o seu computador.'
    : 'Escolha a pasta que contém o arquivo game_scarlett_master.exe. O Sanjake vai lembrar dela.';
  const action = gameRunning || ready
    ? h('button', { class: 'btn launch ' + (gameRunning ? 'danger' : 'primary'), onclick: playGame }, icon(gameRunning ? 'stop' : 'play'), gameRunning ? 'Encerrar jogo' : 'Jogar agora')
    : h('button', { class: 'btn primary launch', onclick: missing ? () => setPage('tools') : pickGameFolder },
      icon(missing ? 'tools' : 'folder'), missing ? 'Ver instalação' : 'Escolher pasta');
  content.append(h('section', { class: 'hero' },
    h('div', { class: 'hero-copy' },
      h('h1', null, title), h('p', null, note), action)));
  if (!ready && !missing && state.gameDir) content.append(banner(state.status?.gameExeState === 'empty'
    ? 'O arquivo do jogo está vazio. Verifique se a instalação terminou.'
    : t('Não encontrei o jogo em ') + state.gameDir + t('. Escolha a pasta que contém o executável.'), 'warn'));
  if (lastLaunchError) content.append(banner(lastLaunchError, 'warn'));
  if (updateCheck === 'new' && updateRelease) {
    content.append(h('div', { class: 'tool-card wide', style: 'margin-bottom:12px' },
      h('div', { class: 'tool-title' }, tr('Nova versão disponível: v', 'New version available: v') + updateRelease.version),
      h('div', { class: 'tool-note' }, tr('Atualizar baixa do GitHub, confere e instala por cima desta pasta; os saves, as configurações e o cache ficam.',
        'Update downloads it from GitHub, checks it and installs it over this folder; your saves, settings and cache stay.')),
      h('div', { class: 'tool-actions' },
        h('button', { class: 'btn primary', onclick: () => askUpdateInstall() }, tr('Atualizar para v', 'Update to v') + updateRelease.version),
        h('button', { class: 'btn', onclick: openUpdateNotes }, tr('Ver notas da versão', 'Release notes')),
      ),
    ));
  }
  const quick = h('section', { class: 'section quick-settings', 'aria-label': tr('Ajustes rápidos', 'Quick settings') });
  displayRows(quick);
  upscalingRows(quick);
  frameGenerationRow(quick);
  content.append(quick);
  const shortcuts = [
    ['wand', 'Ajustar para este PC', 'Veja a sugestão antes de aplicar.', recommendNow],
    ['balance', 'Escolher um perfil', 'Priorize fluidez ou qualidade visual.', () => setPage('profiles')],
    ['keyboard', 'Configurar controles', 'Escolha as teclas e o controle.', () => setPage('controls')],
  ];
  content.append(h('h2', { class: 'home-title' }, 'Personalize sua experiência'),
    h('div', { class: 'shortcuts' }, shortcuts.map(([ico, name, hint, action]) =>
      h('button', { class: 'shortcut', onclick: action }, icon(ico), h('strong', null, name), h('span', null, hint)))));
  const res = getSetting('resolution', 'default');
  const facts = [['Resolução', res === 'default' ? 'Padrão do jogo' : res.replace('x', ' × ')],
    ['Limite de quadros', getFrameRate() + ' FPS'], ['Exibição', labelOf('window_mode', getWindowMode())]];
  content.append(h('div', { class: 'summary' }, facts.map(([name, value]) =>
    h('div', null, h('span', null, name), h('strong', null, value))),
    h('button', { class: 'btn', onclick: () => setPage('game') }, icon('quality'), 'Alterar ajustes')));
}

function statusCard(name, dot, value, title) {
  const val = h('span', { class: 'status-val', title: title || value || '' }, value || '');
  return h('div', { class: 'status-card' },
    h('span', { class: 'status-left' }, h('span', { class: 'dot ' + dot }), h('span', { class: 'status-name' }, name)),
    val,
  );
}

function renderProfiles(content) {
  content.append(h('div', { class: 'reco-card' },
    h('div', null, h('div', { class: 'reco-title' }, 'Qual perfil escolher?'),
      h('div', { class: 'reco-note' }, 'Se tiver dúvida, veja a sugestão baseada na sua tela e na placa de vídeo. Você decide se quer aplicar.')),
    h('button', { class: 'btn primary', onclick: recommendNow }, icon('wand'), 'Ver sugestão')));
  const sec = h('section', { class: 'section' });
  sec.append(sectionTitle('Perfis gráficos', 'Aplicam um conjunto de opções de uma vez. Você pode ajustar tudo depois.'));

  const grid1 = h('div', { class: 'profiles-grid' });
  for (const p of [
    ['Desempenho', 'Mais fluidez, com menos detalhes nas superfícies.', 'gauge'],
    ['Equilíbrio', 'Combina boa imagem com movimentos suaves.', 'balance'],
    ['Qualidade', 'Prioriza nitidez e exige mais do computador.', 'star'],
  ]) {
    grid1.append(profileCard(p[0], p[1], p[2]));
  }
  sec.append(grid1);

  const grid2 = h('div', { class: 'profiles-grid' });
  for (const p of [
    ['Leve', 'Para computadores mais simples. Limite de 30 FPS.', 'feather'],
    ['Balanceado', 'Visual do console · 60 FPS', 'balance'],
    ['Alto', 'Mais detalhes em computadores potentes.', 'layers'],
    ['PS5 Pro', 'Opções do PS5 Pro · 60 FPS', 'flame'],
    ['Para este PC', 'Usa a configuração do seu computador.', 'wand'],
  ]) {
    grid2.append(profileCard(p[0], p[1], p[2]));
  }
  sec.append(h('section', { class: 'expanded' }, h('h3', null, 'Outros perfis'), grid2));
  content.append(sec);

}

function fsrVersion() {
  return state.options.fsr_version || 'default';
}

function prettyFsrModTag(tag) {
  return String(tag || '').replace(/^FSR[_-]?/, 'FSR ').replace(/_/g, ' ');
}

function ensureFsrModChoices() {
  if (fsrModChoices !== null || fsrModLoading) return;
  fsrModLoading = true;
  setTimeout(() => loadFsrModChoices(), 0);
}

async function loadFsrModChoices(force = false) {
  if (force) fsrModLoading = true;
  fsrModListError = '';
  if (currentPage === 'image' || currentPage === 'tools') renderPage();
  try {
    const list = await invoke('list_fsr_modified');
    fsrModChoices = Array.isArray(list) ? list : [];
    const st = state.status || {};
    if (!(fsrModChoice === 'off' || fsrModChoices.some((c) => c.tag === fsrModChoice))) fsrModChoice = '';
    if (!fsrModChoice) {
      if (st.fsrModified && fsrVersion() === 'modified' && fsrModChoices.some((c) => c.tag === st.fsrModifiedVersion)) {
        fsrModChoice = st.fsrModifiedVersion;
      } else if (st.fsrModified) {
        fsrModChoice = 'off';
      } else {
        const rec = fsrModChoices.find((c) => c.recommended) || fsrModChoices[0];
        fsrModChoice = rec ? rec.tag : 'off';
      }
    }
  } catch (e) {
    fsrModListError = typeof e === 'string' ? e : e.message || String(e);
    fsrModChoices = fsrModChoices || [];
  } finally {
    fsrModLoading = false;
    if (currentPage === 'image' || currentPage === 'tools') renderPage();
  }
}

function fsrModifiedRow() {
  const st = state.status || {};
  const installed = !!st.fsrModified;
  const installedTag = installed ? (st.fsrModifiedVersion || '') : '';
  const active = installed && fsrVersion() === 'modified';
  ensureFsrModChoices();
  const choices = fsrModChoices || [];
  const controls = [];

  if (installed) {
    const pretty = prettyFsrModTag(installedTag) || tr('Baixado', 'Downloaded');
    controls.push(h('span', {
      class: 'status-val', title: installedTag, style: 'font-family:inherit;white-space:normal;text-align:right;max-width:300px;' + (active ? 'color:#5fe0a1' : 'color:#ffbd5c'),
    }, active
      ? tr('✓ Baixado e em uso: ', '✓ Downloaded and in use: ') + pretty
      : tr('Baixado, mas desativado: ', 'Downloaded, but disabled: ') + pretty));
  }

  if (fsrModListError) {
    controls.push(h('span', { class: 'status-val', style: 'color:#ff8f8f;max-width:340px;white-space:normal', role: 'alert' }, fsrModListError));
    controls.push(h('button', { type: 'button', class: 'btn btn-sm', onclick: () => loadFsrModChoices(true) }, 'Tentar de novo'));
  } else {
    const versions = ['off'];
    const labels = [tr('Desativado (FSR padrão)', 'Disabled (standard FSR)')];
    if (fsrModLoading) {
      labels[0] = tr('Carregando versões...', 'Loading versions...');
    } else if (choices.length || installedTag) {
      const options = [...choices];
      if (installedTag && !options.some((c) => c.tag === installedTag)) {
        options.unshift({ tag: installedTag, name: prettyFsrModTag(installedTag), sizeMb: 0, recommended: false });
      }
      if (fsrModChoice !== 'off' && !options.some((c) => c.tag === fsrModChoice)) fsrModChoice = installedTag || 'off';
      for (const c of options) {
        const mb = c.sizeMb ? ` • ${Number(c.sizeMb).toLocaleString(locale, { maximumFractionDigits: 1 })} MB` : '';
        const label = `${c.name || c.tag}${c.recommended ? tr(' (recomendada)', ' (recommended)') : ''}${mb}`;
        versions.push(c.tag);
        labels.push(label);
      }
    }
    controls.push(cycleControl(versions, labels, fsrModChoice, async value => {
      fsrModChoice = value;
      if (fsrModChoice === 'off' && fsrVersion() === 'modified') {
        const restore = lastStandardFsr && lastStandardFsr !== 'modified' ? lastStandardFsr : 'default';
        mutate(() => setOptionRaw('fsr_version', restore));
        const ok = await saveNow(false);
        if (ok) toast(tr('FSR modificado desativado. FSR padrão reativado.', 'Modified FSR disabled. Standard FSR restored.'), 'ok');
      }
      if (currentPage === 'image' || currentPage === 'tools') renderPage();
    }, { name: tr('Versão do FSR modificado', 'Modified FSR version'), disabled: fsrModLoading || fsrModBusy }));

    const sameInstalled = !!installedTag && fsrModChoice === installedTag;
    let btnLabel = tr('Baixar', 'Download');
    let btnAction = installFsrModified;
    let btnDisabled = fsrModBusy || fsrModLoading || !fsrModChoice || fsrModChoice === 'off';
    if (sameInstalled && active) {
      btnLabel = tr('Baixado', 'Downloaded');
      btnAction = null;
      btnDisabled = true;
    } else if (sameInstalled) {
      btnLabel = tr('Usar', 'Use');
      btnAction = activateFsrModified;
    }
    if (fsrModBusy) btnLabel = 'Baixando...';
    controls.push(h('button', {
      type: 'button', class: 'btn btn-sm', disabled: btnDisabled,
      title: btnAction === null
        ? tr('FSR modificado baixado e em uso. Escolha "Desativado" ou outra versão em Versão do FSR para voltar ao FSR padrão.',
          'Modified FSR downloaded and in use. Choose "Disabled" or another version under FSR version to return to standard FSR.')
        : tr('Baixa a versão modificada escolhida do repositório OptiScaler Extras, confere o SHA-256 e a seleciona para uso no lugar do FSR padrão. É um DLL de terceiros (não assinado).',
          'Downloads the selected modified version from the OptiScaler Extras repository, checks its SHA-256 and selects it in place of standard FSR. It is an unsigned third-party DLL.'),
      onclick: btnAction || undefined,
    }, btnLabel));
  }

  let hint;
  if (active) {
    hint = tr('FSR modificado baixado e em uso. O FSR padrão fica desativado enquanto ele estiver selecionado; escolha "Desativado" acima (ou outra versão em Versão do FSR) para voltar ao FSR padrão.',
      'Modified FSR downloaded and in use. Standard FSR stays disabled while it is selected; choose "Disabled" above (or another version under FSR version) to return to standard FSR.');
  } else if (installed) {
    hint = tr('FSR modificado baixado, mas desativado: o FSR padrão está em uso. Selecione a versão baixada na lista e clique em Usar, ou escolha "FSR 4.1 modificado (INT8)" em Versão do FSR.',
      'Modified FSR downloaded, but disabled: standard FSR is in use. Select the downloaded version in the list and click Use, or choose "FSR 4.1 modified (INT8)" under FSR version.');
  } else {
    hint = tr('Escolha uma versão modificada (INT8) do repositório OptiScaler Extras e baixe; "Desativado" mantém só o FSR padrão. Depois de baixar, ela é selecionada e passa a ser usada no lugar do FSR padrão.',
      'Pick a modified version (INT8) from the OptiScaler Extras repository and download it; "Disabled" keeps standard FSR only. After downloading, it is selected and used in place of standard FSR.');
  }
  const control = h('div', { style: 'display:flex;align-items:center;gap:10px;flex-wrap:wrap;justify-content:flex-end' }, controls);
  return rowNode({ key: 'fsr_modified', label: 'FSR 4.1 modificado (INT8)', hint, control });
}

async function activateFsrModified() {
  if (fsrModBusy) return;
  const prev = fsrVersion();
  if (prev !== 'modified') lastStandardFsr = prev;
  const tag = (state.status && state.status.fsrModifiedVersion) || fsrModChoice;
  fsrModChoice = tag;
  mutate(() => setOptionRaw('fsr_version', 'modified'));
  const saved = await saveNow(false);
  if (saved) {
    toast(tr('FSR modificado selecionado e em uso: ', 'Modified FSR selected and in use: ') + tag + tr('. FSR padrão desativado.', '. Standard FSR disabled.'), 'ok');
  }
  if (currentPage === 'image' || currentPage === 'tools') renderPage();
}

async function installFsrModified() {
  if (fsrModBusy || !fsrModChoice || fsrModChoice === 'off') return;
  const prev = fsrVersion();
  if (prev !== 'modified') lastStandardFsr = prev;
  const tag = fsrModChoice;
  fsrModBusy = true;
  if (currentPage === 'image' || currentPage === 'tools') renderPage();
  try {
    const installedTag = await invoke('install_fsr_modified', { tag });
    const boot = await invoke('bootstrap');
    state.status = boot.status;
    mutate(() => setOptionRaw('fsr_version', 'modified'));
    fsrModChoice = installedTag;
    const saved = await saveNow(false);
    if (!saved) throw new Error(tr('O FSR modificado foi baixado, mas não foi possível salvar a seleção.', 'Modified FSR was downloaded, but the selection could not be saved.'));
    toast(tr('FSR modificado baixado, selecionado e em uso: ', 'Modified FSR downloaded, selected and in use: ') + installedTag + tr('. FSR padrão desativado.', '. Standard FSR disabled.'), 'ok');
  } catch (e) {
    toast(typeof e === 'string' ? e : e.message || String(e), 'err');
  } finally {
    fsrModBusy = false;
    if (currentPage === 'image' || currentPage === 'tools') renderPage();
  }
}

async function installXess() {
  if (xessBusy) return;
  xessBusy = true;
  if (currentPage === 'tools') renderPage();
  try {
    const msg = await invoke('install_xess');
    const boot = await invoke('bootstrap');
    state.status = boot.status;
    toast(msg, 'ok');
  } catch (e) {
    toast(typeof e === 'string' ? e : e.message || String(e), 'err');
  } finally {
    xessBusy = false;
    if (currentPage === 'tools') renderPage();
  }
}

function renderStatus(content) {
  const hwd = hw();
  const st = state.status || {};
  const stSec = h('section', { class: 'section' });
  stSec.append(sectionTitle('Suporte', 'Confira a instalação, encontre seus arquivos ou faça um teste de desempenho.'));
  const grid = h('div', { class: 'status-grid' });
  const gameDot = st.gameExeState === 'ok' ? 'ok' : 'bad';
  const gameVal = st.gameExeState === 'ok' ? 'Jogo encontrado' : st.gameExeState === 'empty' ? 'arquivo vazio' : state.gameDir ? 'não encontrado' : 'pasta não escolhida';
  grid.append(statusCard('Pasta do jogo', gameDot, gameVal, state.gameDir));
  grid.append(statusCard('Programa do Sanjake', st.sanjakeExe ? 'ok' : 'bad', st.sanjakeExe ? 'encontrado' : 'ausente'));
  grid.append(statusCard('Direct3D 12 Agility SDK', st.agility ? 'ok' : 'bad', st.agility ? 'encontrado' : 'ausente'));
  grid.append(statusCard('AMD FidelityFX (FSR)', st.fsr ? 'ok' : 'warn', st.fsr ? 'encontrado' : 'ausente (opcional)'));
  const fsrModActive = st.fsrModified && fsrVersion() === 'modified';
  grid.append(statusCard('AMD FSR 4.1 modificado (INT8)', st.fsrModified ? (fsrModActive ? 'ok' : 'warn') : 'warn',
    st.fsrModified
      ? (fsrModActive ? (st.fsrModifiedVersion || tr('Baixado e em uso', 'Downloaded and in use')) : tr('Baixado (desativado)', 'Downloaded (disabled)'))
      : 'não baixado (Ajustes → Imagem)',
    st.fsrModified ? (st.fsrModifiedVersion || '') : 'Baixe em Ajustes → Imagem → Versão do FSR.'));
  if (hw().hasNvidia) grid.append(statusCard('NVIDIA DLSS', st.dlss ? (st.dlssRr ? 'ok' : 'warn') : 'warn', st.dlss ? (st.dlssRr ? 'encontrado' : 'sem Ray Reconstruction') : 'ausente (opcional)'));
  if (st.xess) {
    grid.append(statusCard('Intel XeSS (geração de quadros)', 'ok', 'encontrado'));
  } else {
    grid.append(h('div', { class: 'status-card' },
      h('span', { class: 'status-left' }, h('span', { class: 'dot warn' }), h('span', { class: 'status-name' }, 'Intel XeSS (geração de quadros)')),
      h('button', {
        type: 'button', class: 'btn btn-sm', disabled: xessBusy,
        title: 'Baixa o SDK 3.0.2 da Intel (~77 MB) em bin\\xess e confere o SHA-256 e a assinatura Intel.',
        onclick: installXess,
      }, xessBusy ? 'Baixando...' : 'Obter'),
    ));
  }
  grid.append(statusCard('SDL3 (outros controles)', st.sdl ? 'ok' : 'warn', st.sdl ? 'encontrado' : 'ausente (opcional)'));
  const cacheEl = h('span', { class: 'status-val', 'data-cache-size': '1' }, cacheBytes == null ? t('Medindo...') : fmtBytes(cacheBytes));
  grid.append(h('div', { class: 'status-card' }, h('span', { class: 'status-left' }, h('span', { class: 'dot ok' }), h('span', { class: 'status-name' }, 'Cache de shaders')), cacheEl));
  if (hwd.driverMonthYear) grid.append(statusCard('Driver da placa', hwd.driverOld ? 'warn' : 'ok', `${hwd.driverVersion || ''} (${hwd.driverMonthYear})${hwd.driverOld ? t(' · desatualizado') : ''}`, hwd.driverOld ? 'Atualize o driver para evitar crashes e texturas pretas.' : ''));
  if (hwd.gpu) grid.prepend(statusCard('Placa de vídeo', 'ok', hwd.gpu));
  stSec.append(h('section', { class: 'expanded' }, h('h3', null, 'Verificar instalação e componentes'), grid));
  content.append(stSec);

  if (cacheBytes == null) {
    invoke('measure_cache').then((b) => { cacheBytes = b; updateCacheLabels(); }).catch(() => {});
  }
}
function updateCacheLabels() {
  document.querySelectorAll('[data-cache-size]').forEach((el) => { el.textContent = cacheBytes == null ? t('Medindo...') : fmtBytes(cacheBytes); });
}
function profileCard(name, sub, ico) {
  const active = lastProfile === name;
  return h('button', { class: 'profile-card' + (active ? ' active' : ''), onclick: () => chooseProfile(name) },
    h('span', { class: 'profile-ico', html: ICONS[ico] || ICONS.star }),
    h('span', null, h('div', { class: 'profile-name' }, name), h('div', { class: 'profile-sub' }, sub)),
  );
}
function resolutionChoices() {
  const cur = getSetting('resolution', 'default');
  const list = [...RESOLUTIONS];
  if (cur && !list.includes(cur)) list.push(cur);
  return list;
}
function rateControl(compact = false) {
  const value = getFrameRate();
  const wrap = h('div', { class: 'slider-wrap' });
  const val = h('span', { class: 'slider-value' }, `${value} FPS`);
  const range = h('input', { type: 'range', min: 15, max: 240, step: 1, value: String(value), 'aria-label': 'Limite de FPS' });
  range.addEventListener('input', () => {
    const n = Number(range.value);
    val.textContent = `${n} FPS`;
    mutate(() => applyFrameRate(n));
  });
  wrap.append(val, range);
  if (!compact) {
    for (const q of [30, 60, 120, 240]) {
      const def = q === 60;
      wrap.append(h('button', {
        type: 'button', class: 'btn-mini', title: def ? 'Voltar ao padrão (60 FPS)' : `${q} FPS`,
        onclick: () => { range.value = String(q); val.textContent = `${q} FPS`; mutate(() => applyFrameRate(q)); },
      }, def ? 'Padrão' : String(q)));
    }
  } else {
    wrap.append(h('button', { type: 'button', class: 'btn-mini', title: 'Voltar ao padrão (60 FPS)', onclick: () => { range.value = '60'; val.textContent = '60 FPS'; mutate(() => applyFrameRate(60)); } }, 'Padrão'));
  }
  return wrap;
}
function frameGenOptions() {
  return ['off', 'xess2x', 'xess3x', 'xess4x', 'fsr2x', 'fsr3x', 'fsr4x', 'dlss2x', 'dlss3x', 'dlss4x', 'mvfg2x', 'mvfg3x', 'mvfg4x'];
}
function frameGenControl() {
  const cur = readFrameGen();
  const opts = frameGenOptions();
  const vals = opts.includes(cur) ? opts : [...opts, cur];
  return cycleControl(vals, vals.map(v => SPECIAL_LABELS.frame_gen_ui[v] || v), cur, v => mutate(() => applyFrameGen(v)));
}
function sharpeningChoices() { return ['default', 'off', '0.1', '0.2', '0.3', '0.4', '0.5', '0.6', '0.7', '0.8', '0.9', '1']; }

async function pickGameFolder() {
    try {
      const picked = await dialogOpen({ directory: true, multiple: false, title: 'Escolha a pasta que contém game_scarlett_master.exe' });
      const dir = Array.isArray(picked) ? picked[0] : picked;
      if (dir) {
        state.gameDir = String(dir);
        markDirty();
        await saveNow(false);
        if (currentPage === 'game' || currentPage === 'overview') renderPage();
      }
    } catch (e) { toast(String(e), 'err'); }
}

function folderCard() {
  const ok = state.status && state.status.gameExeState === 'ok';
  const stateText = state.status ? state.status.gameExeState : 'missing';
  const badge = h('span', { class: 'folder-badge ' + (ok ? 'ok' : 'bad') }, ok ? 'Jogo encontrado' : stateText === 'empty' ? 'Arquivo vazio' : 'Jogo não encontrado');
  const input = folderInput(state.gameDir, 'Ex.: D:\\Games\\GTA6', pickGameFolder, async (v) => {
    state.gameDir = v;
    markDirty();
    await saveNow(false);
    if (currentPage === 'game' || currentPage === 'overview') renderPage();
  });
  const card = h('div', { class: 'folder-card' },
    h('div', { class: 'folder-head' }, h('span', { class: 'folder-title' }, 'Pasta do jogo'), badge),
    h('div', { class: 'folder-hint' }, 'Use Procurar para escolher a pasta onde está o arquivo game_scarlett_master.exe.'),
    input,
  );
  card.dataset.search = 'game folder pasta do jogo game_dir folder game_scarlett_master.exe';
  return card;
}

function displayRows(list) {
  list.append(customRow({
    key: 'console', label: 'Console', hint: 'A opção Series S usa menos recursos. A Series X prioriza a qualidade visual.',
    control: cycleControl(['x', 's'], ['Xbox Series X', 'Xbox Series S'], state.console, (v) => mutate(() => { state.console = v; })),
  }));
  list.append(customRow({
    key: 'resolution', label: 'Resolução', hint: 'Define o tamanho da imagem enviada à tela. Se o jogo ficar lento, experimente uma resolução menor.',
    control: selectControl('resolution', resolutionChoices(), getSetting('resolution', 'default'), (v) => mutate(() => setSettingRaw('resolution', v))),
  }));
}

function upscalingRows(list) {
  list.append(customRow({
    key: 'upscaler', label: tr('Upscaling (reconstrução)', 'Upscaling'), hint: 'Escolhe quem reconstrói a imagem. FSR e DLSS substituem o método interno do jogo.',
    control: selectControl('upscaler', ['default', 'fsr', 'dlss', 'off'], getUpscaler(), (v) => mutate(() => setSettingRaw('upscaler', v))),
  }));
  list.append(customRow({
    key: 'upscaler_mode', label: 'Qualidade de imagem', hint: 'Define a resolução interna do FSR ou DLSS. Nativa usa 100% de cada dimensão, Qualidade cerca de 67%, Equilibrado 58% e Desempenho 50%.',
    control: selectControl('upscaler_mode', ['default', 'native', 'ultra quality', 'quality', 'balanced', 'performance', 'ultra performance'], getUpscalerMode(), (v) => mutate(() => applyUpscalerMode(v))),
  }));
}

function frameGenerationRow(list) {
  list.append(customRow({
    key: 'frame_generation', label: 'Geração de quadros', hint: 'Insere quadros entre os renderizados. Requer FSR ou DLSS como reconstrutor. O XeSS baixa os componentes da Intel no primeiro uso.',
    control: frameGenControl(),
  }));
}

function renderGame(content) {
  content.append(folderCard());
  const sec = h('section', { class: 'section' });
  sec.append(sectionTitle('Jogo', 'Ajuste a tela, o idioma e como você quer jogar.'));
  const list = h('div');
  displayRows(list);
  list.append(customRow({
    key: 'window_mode', label: 'Modo de janela', hint: 'Alterna entre janela, tela cheia sem bordas e tela cheia. Alt+Enter também alterna durante o jogo.',
    control: cycleControl(['windowed', 'borderless', 'fullscreen'], ['Janela', 'Sem bordas', 'Tela cheia'], getWindowMode(), (v) => mutate(() => applyWindowMode(v))),
  }));
  const displays = hw().displays || [];
  if (displays.length > 1) {
    const monVals = ['primary', ...displays.map((d) => d.device)];
    const monLabels = ['Principal (o que o Windows escolhe)', ...displays.map((d, i) => `Monitor ${i + 1}: ${d.width} × ${d.height}, ${d.hz} Hz${d.primary ? t(' (principal)') : ''}`)];
    const cur = opt('monitor', 'primary');
    list.append(customRow({
      key: 'monitor', label: 'Monitor', hint: 'Onde o jogo abre, num PC com dois monitores ou mais.',
      control: cycleControl(monVals, monLabels, cur, v => mutate(() => setOptionRaw('monitor', v))),
    }));
  }
  list.append(customRow({
    key: 'screen_size', label: 'Imagem no tamanho da tela', hint: 'Mais nítida abaixo de 4K: informa ao jogo o tamanho real do monitor.',
    control: toggleControl(opt('screen_size', 'on') === 'on', (v) => mutate(() => setOptionRaw('screen_size', v ? 'on' : 'off'))),
  }));
  list.append(customRow({
    key: 'frame_rate', label: 'Limite de quadros por segundo', hint: 'Escolha 60 para movimentos mais suaves ou 30 para exigir menos do computador.',
    control: rateControl(false),
  }));
  upscalingRows(list);
  list.append(customRow({
    key: 'upscaler_sharpening', label: 'Nitidez', hint: 'Realça as bordas depois de ampliar a imagem com FSR ou DLSS.',
    control: selectControl('upscaler_sharpening', sharpeningChoices(), getSharpening(), (v) => mutate(() => setSettingRaw('upscaler_sharpening', v))),
  }));
  frameGenerationRow(list);
  list.append(customRow({
    key: 'fg_backend', label: 'Backend da geração DLSS', hint: 'O do sanjake (NGX) ou o NVIDIA Streamline. Precisa da geração de quadros DLSS; vale na próxima abertura.',
    control: selectControl('fg_backend', ['default', 'ngx', 'streamline'], opt('fg_backend', 'ngx'), (v) => mutate(() => setOptionRaw('fg_backend', v))),
  }));
  list.append(customRow({
    key: 'low_latency', label: 'Baixa latência', hint: 'Usa Anti-Lag 2 na AMD ou Reflex na NVIDIA para reduzir o atraso dos comandos. Anti-Lag 2 pausa com geração de quadros.',
    control: selectControl('low_latency', ['antilag2', 'reflex', 'boost', 'off'], getLowLatency(), (v) => mutate(() => applyLowLatency(v))),
  }));
  const tdChoices = ['default', 'full', '1 level down', '2 levels down'];
  list.append(customRow({
    key: 'texture_detail', label: 'Detalhe das texturas', hint: 'Reduz o detalhe das texturas carregadas para aliviar o uso de VRAM. Confira a memória pelo F9.',
    control: selectControl('texture_detail', tdChoices, getSetting('texture_detail', 'default'), (v) => mutate(() => setSettingRaw('texture_detail', v))),
  }));
  list.append(customRow({
    key: 'motion_blur', label: 'Desfoque de movimento', hint: 'Aplica um rastro visual ao movimento. A intensidade e o limite ficam em Imagem.',
    control: selectControl('motion_blur', ['default', 'off', 'on'], getSetting('motion_blur', 'default'), (v) => mutate(() => setSettingRaw('motion_blur', v))),
  }));
  list.append(customRow({
    key: 'first_person', label: 'Primeira pessoa', hint: 'Usa a câmera pelos olhos do personagem a pé e ao dirigir. F7 também alterna nas versões compatíveis.',
    control: selectControl('first_person', ['default', 'off', 'on'], getSetting('first_person', 'default'), (v) => mutate(() => setSettingRaw('first_person', v))),
  }));
  const langChoices = ['default', 'pt-BR', 'en', 'es', 'de', 'fr', 'it', 'pl', 'tr', 'ru', 'zh-CN', 'zh-TW'];
  list.append(customRow({
    key: 'language', label: 'Idioma do menu', hint: 'Altera os menus F9 e F10. Para mudar o idioma do jogo, abra Ajustes → Imagem.',
    control: selectControl('language_menu', langChoices, getSetting('language', 'default'), (v) => mutate(() => setSettingRaw('language', v))),
  }));
  const skipDef = maps.labelByKey.skip_intro;
  if (skipDef) list.append(defRow(skipDef, 'runtime'));
  const extra = h('section', { class: 'expanded' }, h('h3', null, 'Mais opções de imagem e desempenho'));
  for (const row of [...list.children]) {
    if (['console','upscaler','upscaler_mode','upscaler_sharpening','fg_backend','frame_generation','low_latency','texture_detail'].includes(row.dataset.key)) extra.append(row);
  }
  sec.append(list, extra);
  content.append(sec);

  // Stores
  const storeSec = h('section', { class: 'section' });
  storeSec.append(sectionTitle('Edições e complementos (XStore offline)', 'Simulação offline. Não instala conteúdo nem altera a conta da loja.'));
  const storeList = h('div');
  for (const pack of state.storePacks) {
    const cur = opt(pack.key, 'off') === 'on';
    storeList.append(customRow({
      key: pack.key, label: pack.label, hint: t(pack.hint) + ` Store ID: ${pack.id}`,
      control: toggleControl(cur, (v) => mutate(() => setOptionRaw(pack.key, v ? 'on' : 'off'))),
    }));
  }
  const ownedInput = textInput({
    value: opt('store_owned', ''), placeholder: 'Ex.: 9NBLGGH4R2V6, 9P1234567890', mono: true, upper: true,
    onChange: (v) => mutate(() => setOptionRaw('store_owned', v)),
  });
  storeList.append(customRow({
    key: 'store_owned', label: 'IDs adicionais da loja, separados por vírgulas', hint: 'Acrescenta IDs ao XStore offline. Um ID listado aqui continua ativo mesmo com o interruptor do pacote desligado.',
    control: h('div', { class: 'field-stack', style: 'width:340px;max-width:100%' }, ownedInput),
  }));
  storeSec.append(storeList);
  content.append(h('section', { class: 'expanded' }, h('h3', null, 'Edições e complementos'), storeSec));
}

function renderDefsSection(content, defs, kind, searchKey) {
  if (!defs.length) return;
  const wrap = h('div');
  for (const def of defs) wrap.append(defRow(def, kind));
  content.append(wrap);
}

function renderImage(content) {
  content.append(searchBox('Filtrar opções de imagem...'));
  const sec = h('section', { class: 'section' });
  sec.append(sectionTitle('Imagem', 'Ajuste o brilho, as cores, os efeitos e o idioma do jogo.'));
  const imageSettingDefs = state.settingsDefs.filter((d) => d.section === 'Imagem');
  const imageEngineDefs = state.engineDefs.filter((d) => d.section === 'Imagem' && d.key !== 'anisotropy');
  renderDefsSection(sec, imageSettingDefs, 'settings');
  // Versão do DLSS
  sec.append(customRow({
    key: 'dlss_version', label: 'Versão do DLSS', hint: 'A mais nova tem o modelo transformer (preset M). A 3.7.20 é o modelo CNN, mais leve nas RTX 20 e 30. Requer a pasta bin\\dlss-<versão> para versões antigas.',
    control: selectControl('dlss_version', ['newest', '310.5.3', '3.7.20'], opt('dlss_version', 'newest'), (v) => mutate(() => setOptionRaw('dlss_version', v))),
  }));
  sec.append(customRow({
    key: 'anisotropy', label: 'Filtragem anisotrópica 16x', hint: 'Desligada por padrão: a do próprio jogo (2x a 8x). Ligada: chão, ruas e paredes vistos de lado ficam nítidos mais longe. Custa um pouco de desempenho (cerca de 3 a 5% numa RX 7800 XT em 1440p)',
    control: toggleControl(getAnisotropy(), (v) => mutate(() => applyAnisotropy(v))),
  }));
  sec.append(customRow({
    key: 'amd_texture_distance', label: 'Texturas mais nítidas à distância (AMD, 11 GB ou mais)', hint: 'Ligada: distância das texturas em 1,5, mantendo detalhe mais longe com menos pop-in. Custa um pouco de desempenho.',
    control: toggleControl(getAmdTextureDistance(), (v) => mutate(() => applyAmdTextureDistance(v))),
  }));
  for (const def of imageEngineDefs) {
    sec.append(defRow(def, 'engine'));
    if (def.key === 'fsr_version') sec.append(fsrModifiedRow());
  }
  sec.append(banner('Estas opções vão para os ajustes do jogo: no jogo, o F10 ainda as muda; o F9 mostra o painel de desempenho.'));
  content.append(sec);
}

function renderQuality(content) {
  content.append(searchBox('Filtrar opções de qualidade...'));
  content.append(banner('Ajustes experimentais. Alguns valores podem ser ignorados pelo jogo. Mude uma opção de cada vez e volte ao padrão se algo parecer errado.', 'warn'));
  const sec = h('section', { class: 'section' });
  sec.append(sectionTitle('Qualidade', 'Sombras, iluminação, reflexos, água, efeitos e opções internas do jogo.'));
  sec.append(customRow({
    key: 'quality_ultra', label: 'Qualidade ultra (experimental)', hint: 'Coloca as opções gráficas do jogo (sombras, iluminação, reflexos, água, árvores e ray tracing) no nível ultra. Custa FPS e memória da placa. Desligar volta as opções ao padrão.',
    control: toggleControl(getQualityUltra(), (v) => mutate(() => applyQualityUltra(v))),
  }));
  renderDefsSection(sec, state.settingsDefs.filter((d) => d.section === 'Qualidade'), 'settings');
  content.append(sec);
}

function renderWorld(content) {
  content.append(searchBox('Filtrar opções de mundo...'));
  content.append(banner('Ajustes experimentais de população, distância, vegetação, água, veículos e clima. Alguns valores podem ser ignorados pelo jogo.', 'warn'));
  const sec = h('section', { class: 'section' });
  sec.append(sectionTitle('Mundo', 'População, distâncias de detalhe, água, vegetação, veículos e texturas.'));
  renderDefsSection(sec, state.engineDefs.filter((d) => d.section === 'Mundo'), 'engine');
  renderDefsSection(sec, state.settingsDefs.filter((d) => d.section === 'Mundo'), 'settings');
  content.append(sec);
}

function renderMemory(content) {
  const sec = h('section', { class: 'section' });
  sec.append(sectionTitle('Memória e áudio', 'Ajuste o som e o carregamento do cenário. Em caso de dúvida, mantenha os valores padrão.'));
  const memKeys = ['card_budget', 'stream_budget', 'kept_mips_mb', 'subrender_workers', 'pipeline_bg_threads'];
  const runtime = maps.runtimeByKey;
  for (const k of memKeys) if (runtime[k]) sec.append(defRow(runtime[k], 'runtime'));
  renderDefsSection(sec, state.engineDefs.filter((d) => d.section === 'Memória e áudio'), 'engine');
  const audioKeys = ['audio_gain', 'audio_reverb'];
  for (const k of audioKeys) if (runtime[k]) sec.append(defRow(runtime[k], 'runtime'));
  sec.append(customRow({
    key: 'audio_lock', label: 'Manter o áudio do jogo na memória', hint: 'Para som que picota ou engasga em sessões longas; reserva até 1 GB de RAM para ele. Automático: ligado pelo próprio sanjake.',
    control: selectControl('audio_lock', ['auto', 'on', 'off'], opt('audio_lock', 'auto'), (v) => mutate(() => setOptionRaw('audio_lock', v))),
  }));
  content.append(sec);
}

function renderGpu(content) {
  content.append(searchBox('Filtrar opções de GPU e CPU...'));
  const sec = h('section', { class: 'section' });
  sec.append(sectionTitle('GPU e CPU', 'Opções avançadas de processamento. Altere uma por vez para avaliar o resultado.'));
  renderDefsSection(sec, state.runtimeDefs.filter((d) => d.section === 'GPU e CPU'), 'runtime');
  sec.append(h('div', { class: 'section-mark' }, 'Avançado'));
  sec.append(customRow({
    key: 'pipelines_all', label: 'Criar todos os pipelines conhecidos na abertura', hint: 'Menos engasgos; abre mais devagar e usa mais memória. Em placas com menos de 10 GB pode faltar memória.',
    control: toggleControl(getPipelinesAll() === 'on', (v) => mutate(() => applyPipelinesAll(v ? 'on' : 'off'))),
  }));
  sec.append(customRow({
    key: 'priority', label: 'Prioridade acima do normal', hint: 'Põe o jogo à frente dos outros programas abertos, nunca à frente do próprio Windows. Vale na próxima abertura.',
    control: toggleControl(opt('priority', 'on') === 'on', (v) => mutate(() => setOptionRaw('priority', v ? 'on' : 'off'))),
  }));
  sec.append(customRow({
    key: 'mmcss', label: 'Prioridade de jogo do Windows (MMCSS)', hint: 'Põe a thread que mostra os quadros na categoria Games do Windows. Sem outros programas abertos, não deu ganho. Vale na próxima abertura.',
    control: toggleControl(opt('mmcss', 'on') === 'on', (v) => mutate(() => setOptionRaw('mmcss', v ? 'on' : 'off'))),
  }));
  sec.append(customRow({
    key: 'weather_fix', label: 'Correção do clima (experimental)', hint: 'Clima preso num tipo só e estação fora de época: solta o clima e faz a estação acompanhar a história. Vale ao abrir. Faça backup dos saves.',
    control: toggleControl(opt('weather_fix', 'off') === 'on', (v) => mutate(() => setOptionRaw('weather_fix', v ? 'on' : 'off'))),
  }));
  sec.append(customRow({
    key: 'rt_omm', label: 'Opacity micromaps (OMM)', hint: 'Não disponível nesta versão do sanjake: exigiria ray tracing DXR 1.2 com hardware de micromaps, que o sanjake não implementa.',
    disabled: true,
    control: toggleControl(false, () => {}),
  }));
  content.append(sec);
}

function renderShaders(content) {
  const st = state.status || {};
  content.append(banner(locale === 'en' ? `${st.shaderCount || 0} DXIL files installed in bin\\shader-replace. Changes may require recompilation.` : `${st.shaderCount || 0} arquivos DXIL instalados em bin\\shader-replace. Alterações podem exigir recompilação.`));
  const sec = h('section', { class: 'section' });
  sec.append(sectionTitle('Shaders', 'Os shaders controlam como a imagem é desenhada. Use esta área para corrigir problemas gráficos.'));
  renderDefsSection(sec, state.engineDefs.filter((d) => d.section === 'Shaders'), 'engine');
  renderDefsSection(sec, state.runtimeDefs.filter((d) => d.section === 'Shaders'), 'runtime');
  sec.append(h('div', { class: 'tool-card wide', style: 'margin-top:14px' },
    h('div', { class: 'tool-title' }, 'Cache de shaders'),
    h('div', { class: 'tool-note' }, 'Shaders traduzidos e pipelines compilados. O tamanho é medido em Ferramentas.'),
    h('div', { class: 'tool-actions' }, h('button', { class: 'btn', onclick: () => doOpen('cache') }, icon('folder'), 'Abrir pasta do cache')),
  ));
  content.append(sec);
}

function validateBindingValue(value) {
  const keys = value.split(',').map((s) => s.trim()).filter(Boolean);
  const re = /^([A-Za-z0-9]|Space|Enter|Esc|Tab|Shift|Ctrl|Alt|Backspace|Up|Down|Left|Right|Mouse[1-5])$/;
  return keys.every((k) => re.test(k));
}

function renderControls(content) {
  const sec = h('section', { class: 'section' });
  sec.append(sectionTitle('Controles', 'Escolha como jogar e personalize as teclas abaixo.'));
  sec.append(customRow({
    key: 'darner_mouse', label: 'Mouse e teclado', hint: 'Ativa a câmera pelo mouse e as teclas configuradas abaixo. F6 solta ou recaptura o cursor.',
    control: selectControl('darner_mouse', ['off', 'on', 'default'], getSetting('darner_mouse', 'off'), (v) => mutate(() => setSettingRaw('darner_mouse', v))),
  }));
  renderDefsSection(sec, state.engineDefs.filter((d) => d.section === 'Teclado'), 'engine');
  sec.append(customRow({
    key: 'sdl_pads', label: 'Controles Nintendo e outros (SDL3)', hint: 'Para controles que o Windows não lê como de Xbox: Switch Pro, 8BitDo e outros. Usa o SDL3.dll da pasta bin. Com isto ligado, o DualSense fica sem gatilhos adaptativos e sem barra de luz.',
    control: toggleControl(opt('sdl_pads', 'off') === 'on', (v) => mutate(() => setOptionRaw('sdl_pads', v ? 'on' : 'off'))),
  }));
  content.append(sec);

  const keysSec = h('section', { class: 'section' });
  keysSec.append(sectionTitle('Atalhos do teclado e do mouse', 'Separe várias teclas por vírgula (ex.: Space, Mouse1). Para usar, ative Mouse e teclado acima.'));
  const grid = h('div', { class: 'bindings-grid' });
  for (const [name, label] of state.bindingNames) {
    const inp = h('input', { class: 'input', type: 'text', value: state.bindings[name] || '', placeholder: '—', 'aria-label': label });
    inp.addEventListener('change', () => {
      const v = inp.value.trim();
      if (!validateBindingValue(v)) {
        inp.classList.add('invalid');
        toast(locale === 'en' ? `${t(label)}: invalid key. Use letters, digits, Space, Enter, Esc, Tab, Shift, Ctrl, Alt, Backspace, arrow keys or Mouse1–Mouse5.` : `${label}: tecla inválida. Use letras, dígitos, Space, Enter, Esc, Tab, Shift, Ctrl, Alt, Backspace, setas ou Mouse1–Mouse5.`, 'err');
        return;
      }
      inp.classList.remove('invalid');
      mutate(() => { state.bindings[name] = v; });
    });
    grid.append(h('div', { class: 'binding-row' }, h('span', { class: 'binding-label' }, label), inp));
  }
  keysSec.append(grid);
  keysSec.append(h('div', { class: 'tool-actions', style: 'margin-top:10px' },
    h('button', { class: 'btn btn-sm', onclick: () => { mutate(() => { for (const [k, v] of Object.entries(PLAYER_DEFAULTS)) state.bindings[k] = v; }); renderPage(); } }, 'Restaurar teclas padrão'),
  ));
  content.append(keysSec);
}

function fmtRouteSeconds(sec) {
  const s = Number(sec) || 0;
  if (s >= 60) return `${Math.floor(s / 60)}m ${Math.round(s % 60)}s`;
  return `${s.toLocaleString(locale, { minimumFractionDigits: 1, maximumFractionDigits: 1 })} s`;
}

function currentPresetSummary() {
  const res = getSetting('resolution', 'default');
  const resLabel = res === 'default' ? tr('Padrão do jogo', 'Game default') : res.replace('x', ' × ');
  const up = getUpscaler();
  const upLabel = up === 'default' ? tr('Padrão', 'Default') : (SPECIAL_LABELS.upscaler[up] || up);
  const mode = getUpscalerMode();
  const modeLabel = mode === 'default' ? '' : t(labelFor('upscaler_mode', mode, []));
  const fg = readFrameGen();
  const fgLabel = fg === 'off' ? tr('sem geração', 'no frame generation') : (SPECIAL_LABELS.frame_gen_ui[fg] || fg);
  const tex = labelFor('texture_detail', getSetting('texture_detail', 'default'), []);
  const parts = [
    consoleLabel(state.console), resLabel, `${getFrameRate()} FPS`,
    `${upLabel}${modeLabel ? ' ' + modeLabel : ''}`, fgLabel, `${tr('Texturas', 'Textures')}: ${tex}`,
  ];
  return parts.join(' • ');
}

function benchReasonLabel(reason) {
  const labels = {
    RECORDED: ['Concluído', 'Completed'],
    RUN_OK: ['Concluído', 'Completed'],
    INCOMPLETE: ['Série incompleta', 'Incomplete series'],
    INPUT_CHANGED: ['Configuração, rota ou executável alterado', 'Settings, route or executable changed'],
    CLOCK_STALLED: ['Relógio da rota parado', 'Route clock stalled'],
    GAME_EXITED: ['Encerrado pelo jogador', 'Ended by player'],
    STOPPED: ['Interrompido', 'Stopped'],
    TOO_SHORT: ['Gravação curta demais', 'Recording too short'],
    NOT_WRITTEN: ['Rota não foi salva', 'Route was not saved'],
    TIMEOUT: ['Tempo esgotado', 'Timed out'],
    NO_FRAMES: ['Poucos quadros para medir', 'Too few frames to measure'],
    NO_CAMERA: ['Câmera do benchmark não apareceu', 'Benchmark camera did not show'],
    NO_RUN: ['Nenhuma rota para reproduzir', 'No route to replay'],
    NO_START: ['Benchmark não iniciou', 'Benchmark did not start'],
    GPU_FAILURE: ['Falha na GPU', 'GPU failure'],
    LAUNCH_FAILED: ['O jogo não iniciou', 'Game did not start'],
    EXITED: ['Jogo encerrado', 'Game exited'],
  };
  const pair = labels[reason];
  return pair ? tr(pair[0], pair[1]) : String(reason || '—');
}

function benchMemoryText(mem) {
  if (!mem) return tr('Memória: sem amostras', 'Memory: no samples');
  const n = (v) => (v == null ? '—' : Number(v).toLocaleString(locale, { minimumFractionDigits: 2, maximumFractionDigits: 2 }));
  return tr('Memória: RAM privada ', 'Memory: private RAM ')
    + `${n(mem.privateAvgGb)} GB ${tr('(pico', '(peak')} ${n(mem.privatePeakGb)} GB)`
    + ` • Working set ${n(mem.workingAvgGb)} GB (${tr('pico', 'peak')} ${n(mem.workingPeakGb)} GB)`
    + ` • VRAM ${n(mem.gpuDedicatedAvgGb)} GB (${tr('pico', 'peak')} ${n(mem.gpuDedicatedPeakGb)} GB)`
    + ` • ${tr('GPU compartilhada', 'Shared GPU memory')} ${n(mem.gpuSharedAvgGb)} GB (${tr('pico', 'peak')} ${n(mem.gpuSharedPeakGb)} GB)`
    + ` • ${tr('threads', 'threads')} ${mem.threadsPeak ?? '—'}`;
}

function benchReportNode(report) {
  const r = report || {};
  const wrap = h('div', { class: 'bench-result' });
  const ok = ['RECORDED', 'RUN_OK'].includes(r.reason);
  const modeLabel = r.mode === 'replay'
    ? tr(`Reprodução${r.route ? ' • rota #' + r.route : ''}`, `Replay${r.route ? ' • route #' + r.route : ''}`)
    : tr(`Gravação${r.routeSaved && r.route ? ' • rota #' + r.route : ''}`, `Recording${r.routeSaved && r.route ? ' • route #' + r.route : ''}`);
  wrap.append(h('div', { class: 'bench-result-head' },
    h('strong', null, tr('Resultado do benchmark', 'Benchmark result')),
    h('span', { class: 'bench-outcome ' + (ok ? 'ok' : 'warn') }, `${modeLabel} • ${benchReasonLabel(r.reason)}`),
  ));
  if (r.preset) wrap.append(h('div', { class: 'bench-result-line' }, tr('Preset: ', 'Preset: ') + r.preset));
  const metrics = [];
  if (r.series) {
    const s = r.series;
    metrics.push(tr('Execuções válidas', 'Valid runs') + ' ' + s.valid + '/' + s.requested);
    for (const a of s.attempts) {
      const title = a.warmup ? tr('Aquecimento', 'Warmup') : '#' + a.index;
      metrics.push(title + ' • ' + (a.valid ? a.averageFps + ' FPS • 1% low ' + a.low1Fps : benchReasonLabel(a.reason)));
    }
    if (s.valid && s.over50PerMinute != null) metrics.push(
      tr('Quadros acima de 50 ms por minuto', 'Frames above 50 ms per minute') + ' • ' + Number(s.over50PerMinute).toFixed(1) +
      ' • MAD ' + Number(s.fpsMad).toFixed(2) + ' FPS');
    if (s.valid) metrics.push(tr('Medianas das execuções válidas', 'Medians of valid runs') +
      ' • ' + s.minFps + '–' + s.maxFps + ' FPS (min–max)');
  }
  if (r.averageFps != null) {
    const f = (v) => Number(v).toLocaleString(locale, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
    const ms = (v) => Number(v).toLocaleString(locale, { minimumFractionDigits: 2, maximumFractionDigits: 2 });
    metrics.push(tr('Média ', 'Average ') + `${f(r.averageFps)} fps • 1% low ${f(r.low1Fps)} • 0,1% low ${f(r.low01Fps)} fps`);
    metrics.push(tr('Quadros: ', 'Frames: ') + `${r.frames ?? '—'} ${tr('em', 'in')} ${f(r.durationSeconds)} s • ${tr('frame mediano', 'median frame')} ${ms(r.medianMs)} ms • p99 ${ms(r.p99Ms)} ms • ${tr('pior', 'worst')} ${ms(r.worstMs)} ms`);
  } else {
    metrics.push(tr('Sem métricas de quadros suficientes.', 'Not enough frame metrics.'));
  }
  metrics.push(benchMemoryText(r.memory));
  if (r.gpu && r.gpu.samples) {
    metrics.push(tr('GPU: uso médio ', 'GPU: average use ') + `${Number(r.gpu.avgPct).toLocaleString(locale, { maximumFractionDigits: 1 })}% (${tr('pico', 'peak')} ${Number(r.gpu.peakPct).toLocaleString(locale, { maximumFractionDigits: 1 })}%)`);
  }
  if (r.routeFile) metrics.push(tr('Rota: ', 'Route: ') + r.routeFile + (r.routeSaved ? '' : tr(' (não salva)', ' (not saved)')));
  for (const line of metrics) wrap.append(h('div', { class: 'bench-result-line' }, line));
  if (r.error) wrap.append(h('div', { class: 'bench-result-line bench-outcome warn' }, String(r.error)));
  return wrap;
}

function benchLiveContent(st) {
  const box = h('div', { class: 'bench-live', 'data-bench-live': '1' });
  if (st && st.running) {
    const label = st.mode === 'replay'
      ? tr(`Reproduzindo o benchmark${st.route ? ' (rota #' + st.route + ')' : ''}…`, `Replaying benchmark${st.route ? ' (route #' + st.route + ')' : ''}…`)
      : tr('Gravando o benchmark… jogue normalmente; ao terminar, o resultado aparece aqui.', 'Recording benchmark… play normally; the result appears here when it ends.');
    box.append(h('div', { class: 'bench-result-head' },
      h('strong', null, label),
      h('span', { class: 'bench-elapsed', 'data-bench-elapsed': '1' }, `${st.elapsedSeconds || 0} s`),
    ));
    if (st.mode === 'replay') box.append(h('div', { class: 'bench-result-line' }, tr('Feche o jogo (ou use Encerrar) se quiser interromper.', 'Close the game (or use Stop) to interrupt.')));
  } else if (st && st.report) {
    box.append(benchReportNode(st.report));
  } else if (st && st.error) {
    box.append(h('div', { class: 'bench-result-line bench-outcome warn' }, st.error));
  }
  return box;
}

function updateBenchLive(st) {
  const el = document.querySelector('[data-bench-live]');
  if (!el) return;
  if (st && st.running) {
    const counter = el.querySelector('[data-bench-elapsed]');
    if (counter) {
      const s = st.report?.series;
      const done = s?.attempts.filter(a => !a.warmup).length || 0;
      const progress = s ? `${done}/${s.requested} • ` : '';
      counter.textContent = `${progress}${st.elapsedSeconds || 0} s`;
    }
    return;
  }
  const key = `${st?.tag || ''}|${st?.report?.reason || ''}|${st?.error || ''}|${st?.report ? 'report' : 'idle'}`;
  if (el.dataset.benchKey === key) return;
  const fresh = benchLiveContent(st);
  fresh.dataset.benchKey = key;
  el.replaceWith(fresh);
}

async function refreshBenchmarkList(render = true) {
  try { benchList = await invoke('benchmark_list'); } catch { benchList = []; }
  benchLoaded = true;
  if (benchList.length && !benchList.some((r) => r.route === benchSelectedRoute)) benchSelectedRoute = benchList[0].route;
  if (benchList.length === 0) benchSelectedRoute = null;
  if (render && currentPage === 'tools') renderPage();
}

async function refreshBenchmarkState() {
  try {
    const st = await invoke('benchmark_state');
    const wasRunning = benchWasRunning;
    benchStateCache = st;
    benchWasRunning = !!st.running;
    updateBenchLive(st);
    if (wasRunning && !st.running) {
      await refreshBenchmarkList(false);
      if (currentPage === 'tools') renderPage();
      refreshGameRunning();
      if (st.report) {
        const rep = st.report;
        const done = ['RECORDED', 'RUN_OK'].includes(rep.reason);
        const msg = done
          ? tr('Benchmark concluído.', 'Benchmark finished.')
          : tr(`Benchmark encerrado (${benchReasonLabel(rep.reason)}).`, `Benchmark ended (${benchReasonLabel(rep.reason)}).`);
        toast(msg, done ? 'ok' : 'warn');
      } else if (st.error) toast(st.error, 'err');
    }
  } catch {}
}

function renderTools(content) {
  content.append(updatesSection());
  const st = state.status || {};
  const live = benchStateCache || {};
  const benchBusy = !!live.running;
  const gameBusy = gameRunning;
  // Benchmark (VIrage)
  const bench = h('section', { class: 'section' });
  bench.append(sectionTitle(
    tr('Benchmark VIrage e resultados', 'VIrage benchmark and results'),
    tr('Execute qualquer suite ou zona do VIrage com o preset atual. O resultado aparece quando o jogo fecha.', 'Run any VIrage suite or zone with the current preset. The result appears when the game closes.'),
  ));
  const benchCard = h('div', { class: 'tool-card wide' },
    h('div', { class: 'tool-title' }, tr('VIrage • todas as rotas e comparação visual', 'VIrage • all routes and visual comparison')),
    h('div', { class: 'tool-note' }, tr(
      'Escolha uma suite completa ou zona individual (dia/noite, chuva, alta velocidade). Ative a captura visual para gravar vídeo e comparar SSIM/PSNR/nitidez.',
      'Choose a full suite or individual zone (day/night, rain, fast drive). Enable visual capture to record video and compare SSIM/PSNR/sharpness.',
    )),
    h('div', { class: 'tool-note' }, tr('Preset atual: ', 'Current preset: ') + currentPresetSummary()),
  );

  if (!st.benchmarkReady || !st.virageReady) {
    benchCard.append(h('div', { class: 'tool-note' }, tr('Indisponível: scripts\\virage\\suite.py ou scripts\\run-benchmark.ps1 não encontrado.', 'Unavailable: scripts\\virage\\suite.py or scripts\\run-benchmark.ps1 not found.')));
  } else {
    const suites = VIRAGE_TRACK_OPTIONS.slice(0, 6);
    const zones = VIRAGE_TRACK_OPTIONS.slice(6);
    const makeChip = ([id, label]) => h('button', {
      class: 'btn btn-sm' + (virageTrack === id ? ' primary' : ' ghost'),
      disabled: benchBusy || gameBusy,
      onclick: () => { virageTrack = id; renderPage(); },
    }, label.replace(/^(Suite|Zona): /, ''));
    const virageRunBtn = h('button', {
      class: 'btn primary', disabled: benchBusy || gameBusy, onclick: runVirageBenchmark,
    }, icon('play'), tr('Executar VIrage: ', 'Run VIrage: ') + virageTrack);
    const virageCmpBtn = h('button', {
      class: 'btn ghost', disabled: benchBusy, onclick: compareVirageVideos,
    }, tr('Comparar vídeos', 'Compare videos'));
    benchCard.append(
      h('div', { style: 'margin-top:12px' },
        h('div', { class: 'tool-note', style: 'margin-bottom:6px;font-weight:600' }, tr('Suites VIrage', 'VIrage Suites')),
        h('div', { style: 'display:flex;flex-wrap:wrap;gap:6px;margin-bottom:10px' }, ...suites.map(makeChip)),
        h('div', { class: 'tool-note', style: 'margin-bottom:6px;font-weight:600' }, tr('Zonas individuais', 'Individual Zones')),
        h('div', { style: 'display:flex;flex-wrap:wrap;gap:6px;margin-bottom:12px' }, ...zones.map(makeChip)),
      ),
      h('div', { class: 'bench-controls', style: 'padding-top:10px;border-top:1px solid rgba(255,255,255,.08)' },
        h('span', { class: 'bench-field' },
          h('span', null, tr('Execuções medidas', 'Measured runs')),
          cycleControl([1, 2, 3, 5, 10], ['1', '2', '3', '5', '10'], benchRuns, v => { benchRuns = v; },
            { name: tr('Execuções medidas', 'Measured runs'), disabled: benchBusy || gameBusy || virageVisual })),
        h('label', null, h('input', { type: 'checkbox', checked: benchWarmup, disabled: benchBusy || gameBusy || virageVisual,
          onchange: e => { benchWarmup = e.target.checked; } }), tr(' Aquecimento extra', ' Extra warmup')),
        h('label', null, h('input', {
          type: 'checkbox', checked: virageVisual, disabled: benchBusy || gameBusy,
          onchange: (e) => { virageVisual = e.target.checked; renderPage(); },
        }), tr(' Captura visual (vídeo)', ' Visual capture (video)')),
        virageRunBtn,
        virageCmpBtn,
      ),
    );
  }
  benchCard.append(benchLiveContent(benchStateCache));
  bench.append(benchCard);
  renderStatus(content);

  // Logs / cache
  const diag = h('section', { class: 'section' });
  diag.append(sectionTitle('Logs, cache e pastas', 'Arquivos locais da execução e diagnóstico.'));
  const dataDir = (state.paths && state.paths.dataDir) || '';
  const dataCard = h('div', { class: 'tool-card wide', style: 'margin-bottom:10px' });
  const dataInput = h('input', { class: 'input mono wide', type: 'text', value: dataDir, placeholder: 'Padrão do Windows', 'aria-label': 'Pasta dos saves' });
  const commitDataDir = async () => {
    const value = dataInput.value.trim();
    if (!value) { dataInput.value = dataDir; return; }
    await applyDataDir(value);
  };
  dataInput.addEventListener('change', commitDataDir);
  dataInput.addEventListener('keydown', (e) => { if (e.key === 'Enter') { e.preventDefault(); dataInput.blur(); } });
  const browseDataDir = async () => {
    try {
      const picked = await dialogOpen({ directory: true, multiple: false, title: 'Escolha a pasta dos saves (outra instalação do SANJAKE ou a pasta data dela)', defaultPath: dataDir || undefined });
      const dir = Array.isArray(picked) ? picked[0] : picked;
      if (dir) await applyDataDir(String(dir));
    } catch (e) { toast(String(e), 'err'); }
  };
  dataCard.append(
    h('div', { class: 'tool-title' }, 'Pasta dos saves'),
    h('div', { class: 'tool-note' }, 'Onde ficam os saves do jogo e as configurações dele. Escolha a pasta de outra instalação do SANJAKE (ou a pasta data dela) para jogar com os mesmos saves em todas as versões, sem importar nada. O jogo precisa estar fechado para mudar.'),
    h('div', { class: 'field-stack', style: 'margin-top:10px' },
      dataInput,
      h('button', { class: 'btn btn-sm', onclick: browseDataDir }, icon('folder'), 'Procurar'),
      h('button', { class: 'btn btn-sm ghost', onclick: () => applyDataDir(null) }, 'Padrão'),
    ),
  );
  diag.append(dataCard);
  const grid = h('div', { class: 'tool-grid' });
  grid.append(h('div', { class: 'tool-card' },
    h('div', { class: 'tool-title' }, 'Logs da execução'),
    h('div', { class: 'tool-note' }, 'play.log é o log da última sessão. O relatório ZIP tira o seu usuário do Windows dos arquivos.'),
    h('div', { class: 'tool-actions' },
      h('button', { class: 'btn btn-sm', onclick: () => doOpen('logs') }, icon('folder'), 'Abrir logs'),
      h('button', { class: 'btn btn-sm', onclick: exportLogs }, 'Exportar ZIP'),
    ),
  ));
  grid.append(h('div', { class: 'tool-card' },
    h('div', { class: 'tool-title' }, 'Pasta de dados'),
    h('div', { class: 'tool-note' }, 'Saves, settings.ini e crashes.log do jogo.'),
    h('div', { class: 'tool-note mono', style: 'word-break:break-all' }, dataDir),
    h('div', { class: 'tool-actions' },
      h('button', { class: 'btn btn-sm', onclick: () => doOpen('saves') }, icon('folder'), 'Abrir saves'),
      h('button', { class: 'btn btn-sm', onclick: () => doOpen('settings') }, icon('folder'), 'Abrir dados'),
      h('button', { class: 'btn btn-sm', onclick: () => doOpen('backups') }, icon('folder'), 'Backups'),
    ),
  ));
  grid.append(h('div', { class: 'tool-card' },
    h('div', { class: 'tool-title' }, 'Cache de shaders'),
    h('div', { class: 'tool-note' }, 'O tamanho é medido no disco. Limpar só é necessário depois de uma atualização que o quebre.'),
    h('div', { class: 'tool-note', 'data-cache-size': '1' }, cacheBytes == null ? 'Tamanho: medindo...' : t('Tamanho: ') + `${fmtBytes(cacheBytes)}`),
    h('div', { class: 'tool-actions' },
      h('button', { class: 'btn btn-sm', onclick: measureCacheNow }, 'Medir tamanho'),
      h('button', { class: 'btn btn-sm', onclick: () => doOpen('cache') }, icon('folder'), 'Abrir pasta'),
      h('button', { class: 'btn btn-sm danger', onclick: clearCacheNow }, icon('trash'), 'Limpar cache'),
    ),
  ));
  grid.append(h('div', { class: 'tool-card' },
    h('div', { class: 'tool-title' }, 'Shaders substituídos'),
    h('div', { class: 'tool-note' }, locale === 'en' ? `${st.shaderCount || 0} DXIL files in bin\\shader-replace.` : `${st.shaderCount || 0} arquivos DXIL em bin\\shader-replace.`),
    h('div', { class: 'tool-actions' }, h('button', { class: 'btn btn-sm', onclick: () => doOpen('shaders') }, icon('folder'), 'Abrir pasta')),
  ));
  diag.append(grid);


  // Mods
  const modsSec = h('section', { class: 'section' });
  modsSec.append(sectionTitle('Mods DLL / ASI', 'Um mod roda o próprio código dentro do jogo. Só instale mods de fontes confiáveis.'));
  const modCard = h('div', { class: 'tool-card wide' });
  const modDef = maps.runtimeByKey.mods;
  if (modDef) {
    const cur = opt('mods', 'on') === 'on';
    modCard.append(h('div', { class: 'row-control', style: 'justify-content:space-between;max-width:100%;width:100%;min-width:0' },
      h('div', { class: 'row-text' }, h('div', { class: 'row-label' }, 'Carregar mods DLL / ASI'), h('div', { class: 'row-hint' }, modDef.hint)),
      toggleControl(cur, (v) => mutate(() => { setOptionRaw('mods', v ? 'on' : 'off'); renderPage(); })),
    ));
  }
  const modList = h('div', { class: 'mod-list' });
  if (!state.mods || state.mods.length === 0) {
    modList.append(h('div', { class: 'tool-note' }, 'Nenhum mod na pasta mods. Coloque o .dll ou .asi de um mod nela.'));
  } else {
    for (const m of state.mods) {
      const mb = m.size >= 1024 * 1024 ? (m.size / 1024 / 1024).toLocaleString(locale, { minimumFractionDigits: 1, maximumFractionDigits: 1 }) + ' MB' : Math.max(1, Math.ceil(m.size / 1024)) + ' KB';
      modList.append(h('div', { class: 'mod-row' },
        h('span', null, h('span', { class: 'mod-name' }, m.name), h('span', { class: 'mod-meta' }, mb)),
        toggleControl(m.on, async (on) => {
          try {
            const list = await invoke('toggle_mod', { name: m.name, on });
            state.mods = list;
            renderPage();
          } catch (e) { toast(String(e), 'err'); }
        }, 'Ligado', 'Desligado'),
      ));
    }
  }
  modCard.append(modList);
  modCard.append(h('div', { class: 'tool-actions' },
    h('button', { class: 'btn btn-sm', onclick: () => doOpen('mods') }, icon('folder'), 'Abrir pasta de mods'),
    h('button', { class: 'btn btn-sm', onclick: async () => { state.mods = await invoke('list_mods'); renderPage(); } }, icon('refresh'), 'Atualizar lista'),
  ));
  modsSec.append(modCard);


  // Panel F9 / engine tools options
  const panelSec = h('section', { class: 'section' });
  panelSec.append(sectionTitle('Painel F9 e log', 'Escolhas de inicialização do painel de desempenho e da gravação de tempos.'));
  const toolOptionKeys = ['perf_overlay', 'panel_scale', 'panel_corner', 'panel_opacity', 'panel_color', 'panel_small_detail', 'card_times'];
  for (const k of toolOptionKeys) {
    const def = maps.engineByKey[k] || maps.runtimeByKey[k];
    if (!def) continue;
    panelSec.append(defRow(def, maps.engineByKey[k] ? 'engine' : 'runtime'));
  }


  // Launcher prefs
  const prefsSec = h('section', { class: 'section' });
  prefsSec.append(sectionTitle('Saves, pastas e este launcher', 'Backup de saves, checagem de memória, fechar ao jogar e pastas personalizadas.'));
  const prefList = h('div');
  prefList.append(customRow({
    key: 'save_backup', label: 'Backup dos saves antes de jogar', hint: 'Copia os saves para a pasta backups antes de cada abertura e guarda os cinco últimos (poucos MB).',
    control: toggleControl(pref('save_backup', 'on') === 'on', (v) => mutate(() => setPrefRaw('save_backup', v ? 'on' : 'off'))),
  }));
  prefList.append(customRow({
    key: 'memory_check', label: 'Checagem de memória', hint: 'Mostra um aviso quando RAM e arquivo de paginação juntos ficam abaixo do recomendado. Desligada: sem checagem.',
    control: toggleControl(pref('memory_check', 'on') === 'on', (v) => mutate(() => setPrefRaw('memory_check', v ? 'on' : 'off'))),
  }));
  prefList.append(customRow({
    key: 'close_on_play', label: 'Fechar esta janela quando o jogo abrir', hint: 'Desligado: o launcher fica aberto enquanto o jogo roda.',
    control: toggleControl(pref('close_on_play', 'off') === 'on', (v) => mutate(() => setPrefRaw('close_on_play', v ? 'on' : 'off'))),
  }));
  const pickDir = async (key, title) => {
    try {
      const picked = await dialogOpen({ directory: true, multiple: false, title });
      const dir = Array.isArray(picked) ? picked[0] : picked;
      if (dir) {
        mutate(() => setPrefRaw(key, String(dir)));
        await saveNow(false);
        if (currentPage === 'tools') renderPage();
      }
    } catch (e) { toast(String(e), 'err'); }
  };
  for (const [key, label, hint] of [
    ['cache_dir', 'Pasta do cache de shaders (cache_dir)', 'Onde ficam os shaders traduzidos e os pipelines compilados. Vazio usa %LOCALAPPDATA%\\sanjake\\cache.'],
  ]) {
    const cur = pref(key, '');
    const inp = h('input', { class: 'input mono wide', type: 'text', value: cur, placeholder: 'Padrão do Windows' });
    inp.addEventListener('change', () => mutate(() => setPrefRaw(key, inp.value.trim())));
    const stack = h('div', { class: 'field-stack' },
      inp,
      h('button', { class: 'btn btn-sm', onclick: () => pickDir(key, hint) }, icon('folder'), 'Procurar'),
      h('button', { class: 'btn btn-sm ghost', onclick: () => { inp.value = ''; mutate(() => setPrefRaw(key, '')); } }, 'Padrão'),
    );
    prefList.append(customRow({ key, label, hint, control: stack }));
  }
  prefList.append(customRow({
    key: 'extra', label: 'Variáveis de ambiente extras', hint: 'No formato NOME=valor; NOME2=valor2. Use o prefixo SANJAKE_. Ex.: SANJAKE_REFRESH=1; SANJAKE_DEBUG=1.',
    control: (() => {
      const inp = h('input', { class: 'input mono wide', type: 'text', value: pref('extra', ''), placeholder: 'SANJAKE_NOME=valor; SANJAKE_OUTRO=valor' });
      inp.addEventListener('change', () => mutate(() => setPrefRaw('extra', inp.value.trim())));
      return h('div', { class: 'field-stack', style: 'width:460px;max-width:100%' }, inp);
    })(),
  }));
  prefsSec.append(prefList);
  for (const [name, section] of [['Arquivos salvos e preferências', prefsSec], ['Pastas, registros e espaço em disco', diag],
    ['Painel de desempenho (F9)', panelSec], ['Teste de desempenho', bench], ['Modificações do jogo', modsSec]]) {
    content.append(h('section', { class: 'expanded' }, h('h3', null, name), section));
  }
}

// ---------- Actions ----------
function fmtDateTime(ms) {
  if (!ms) return '';
  try { return new Date(ms).toLocaleString(locale, { day: '2-digit', month: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit' }); }
  catch { return ''; }
}

async function applyDataDir(picked) {
  try {
    const res = await invoke('change_data_dir', { picked });
    if (!res.changed) {
      if (currentPage === 'tools') renderPage();
      return;
    }
    mutate(() => setPrefRaw('data_dir', res.pref));
    const saved = await saveNow(false);
    if (!saved) {
      if (currentPage === 'tools') renderPage();
      return;
    }
    if (currentPage === 'tools') renderPage();
    const files = (n) => locale === 'en' ? `${n} save ${n === 1 ? "file" : "files"}` : `${n} ${n === 1 ? 'arquivo' : 'arquivos'} de save`;
    if (res.newSaves > 0) {
      await confirmModal({
        title: 'Pasta dos saves alterada',
        message: locale === 'en' ? `The game now uses saves from:\n\n${res.dataDir}\n(${files(res.newSaves)}, latest: ${fmtDateTime(res.newestMs)})\n\nYour previous saves are still in their original folder.` : `O jogo agora usa os saves de:\n\n${res.dataDir}\n(${files(res.newSaves)}, o mais novo de ${fmtDateTime(res.newestMs)})\n\nOs saves da pasta usada antes continuam onde estão.`,
        confirmLabel: 'OK',
        cancelHidden: true,
      });
    } else if (res.oldSaves > 0) {
      const ok = await confirmModal({
        title: 'Copiar saves para a nova pasta?',
        message: locale === 'en' ? `The new folder has no saves. Copy ${files(res.oldSaves)} from the previous folder to ${res.dataDir}? Otherwise you will start without saves. Your old files will remain in place.` : `A nova pasta ainda não tem saves. Copiar ${files(res.oldSaves)} da pasta usada antes para ${res.dataDir}? Se não, o jogo começa lá sem saves; os antigos continuam onde estão.`,
        confirmLabel: 'Copiar saves',
        cancelLabel: 'Não copiar',
      });
      if (ok) {
        try {
          await invoke('copy_data', { from: res.previous, to: res.dataDir });
          toast('Saves copiados. Abra o jogo normalmente e carregue o seu progresso.', 'ok');
        } catch (e) { toast(typeof e === 'string' ? e : (e && e.message ? e.message : String(e)), 'err'); }
      }
    } else {
      toast(locale === 'en' ? `Game saves will be stored in ${res.dataDir}.` : `Os saves do jogo vão ficar em ${res.dataDir}.`, 'ok');
    }
  } catch (e) {
    toast(typeof e === 'string' ? e : (e && e.message ? e.message : String(e)), 'err');
    if (currentPage === 'tools') renderPage();
  }
}

function describeChanges(cs) {
  const lines = [];
  if (cs.console) lines.push(`Console: ${consoleLabel(cs.console)}`);
  for (const [k, v] of Object.entries(cs.options || {})) {
    if (k === 'frame_rate' && v === 'default') continue;
    if (k === 'upscaler_scale' && v === 'default') continue;
    if (k === 'pipeline_hold' && (cs.options && cs.options.pipelines_all)) continue;
    lines.push(`${t(optionLabel(k))}: ${t(labelOf(k, v))}`);
  }
  let restored = 0;
  for (const [k, v] of Object.entries(cs.settings || {})) {
    if (k === 'frame_rate' && cs.options && cs.options.frame_rate && cs.options.frame_rate !== 'default') continue;
    if (v === 'default') { restored++; continue; }
    lines.push(`${t(optionLabel(k))}: ${t(labelOf(k, v))}`);
  }
  if (restored > 0) {
    lines.push(locale === 'en'
      ? `${restored} game settings restored to the title defaults`
      : `${restored} ajustes do jogo restaurados para o padrão do título`);
  }
  for (const [k, v] of Object.entries(cs.prefs || {})) {
    const labels = { quality_ultra: 'Qualidade ultra', close_on_play: 'Fechar ao jogar', memory_check: 'Checagem de memória', save_backup: 'Backup dos saves' };
    lines.push(`${t(labels[k] || k)}: ${t(v === 'on' ? 'Ligado' : v === 'off' ? 'Desligado' : v)}`);
  }
  return lines;
}

function applyChanges(cs) {
  if (cs.console) state.console = cs.console;
  for (const [k, v] of Object.entries(cs.options || {})) state.options[k] = v;
  for (const [k, v] of Object.entries(cs.settings || {})) state.settings[k] = v;
  for (const [k, v] of Object.entries(cs.prefs || {})) state.prefs[k] = v;
  if (cs.options && cs.options.pipelines_all && !cs.options.pipeline_hold) {
    state.options.pipeline_hold = cs.options.pipelines_all === 'on' ? 'all' : 'drawn';
  }
  if (cs.options && cs.options.amd_texture_distance === 'on') {
    if (!cs.settings || !('texture_distance_all' in cs.settings)) {
      if (!state.settings.texture_distance_all || state.settings.texture_distance_all === 'default') state.settings.texture_distance_all = '1.5';
    }
  }
  // Normaliza a geração de quadros e baixa latência se as mudanças tocaram nelas.
  if (cs.options || cs.settings) {
    applyFrameGen(readFrameGen());
    applyLowLatency(getLowLatency());
  }
}

async function chooseProfile(name) {
  try {
    const cs = await invoke('profile_changes', { name });
    const lines = describeChanges(cs);
    if (!lines.length) {
      toast(locale === 'en' ? `The ${t(name)} profile is already active.` : `O perfil ${name} já é o que está configurado.`, 'warn');
      lastProfile = name;
      renderPage();
      return;
    }
    const ok = await confirmModal({
      title: locale === 'en' ? `Apply the ${t(name)} profile?` : `Aplicar o perfil ${name}?`,
      message: locale === 'en' ? `These settings will change for the ${t(name)} profile. You can adjust them later.` : `Ele ajusta estas opções para ${name}. Você pode mudar qualquer coisa depois.`,
      lines,
      confirmLabel: 'Aplicar perfil',
    });
    if (!ok) return;
    applyChanges(cs);
    markDirty();
    lastProfile = name;
    renderPage();
    if (!await saveNow(false)) return;
    toast(locale === 'en' ? `${t(name)} profile applied.` : `Perfil ${name} aplicado.`, 'ok');
  } catch (e) { toast(t('Perfil: ') + (typeof e === 'string' ? e : e.message || e), 'err'); }
}

async function recommendNow() {
  try {
    const cs = await invoke('recommendation_changes');
    const lines = describeChanges(cs);
    if (!lines.length) {
      toast('As configurações já correspondem à sugestão para este PC.', 'warn');
      return;
    }
    const hwd = hw();
    const ok = await confirmModal({
      title: 'Aplicar a sugestão para este PC?',
      message: `${hwd.gpu || t('Placa não identificada')}${hwd.vramGb > 0 ? ' (' + Math.round(hwd.vramGb) + ' GB)' : ''}` + (locale === 'en' ? '. Based on your video memory and display. You can adjust these settings later.' : '. A sugestão considera a memória da placa e a tela. Você pode ajustar as opções depois.'),
      lines,
      confirmLabel: 'Aplicar sugestão',
    });
    if (!ok) return;
    applyChanges(cs);
    markDirty();
    renderPage();
    if (!await saveNow(false)) return;
    toast('Sugestão aplicada para este PC.', 'ok');
  } catch (e) { toast(t('Sugestão: ') + (typeof e === 'string' ? e : e.message || e), 'err'); }
}

async function refreshGameRunning() {
  try {
    const running = await invoke('game_running');
    if (running !== gameRunning) {
      gameRunning = running;
      if (currentPage === 'overview' || currentPage === 'tools') renderPage();
      updatePlayButton();
      updateFooter();
    }
  } catch {}
}

async function endGame() {
  const ok = await confirmModal({
    title: 'Encerrar o jogo?',
    message: 'Fechar o jogo aberto? O progresso desde o último save se perde.',
    confirmLabel: 'Encerrar jogo', danger: true,
  });
  if (!ok) return;
  const btn = document.getElementById('btnPlay');
  if (btn) btn.disabled = true;
  try {
    await invoke('end_game');
    gameRunning = false;
    if (currentPage === 'overview') renderPage();
    updatePlayButton();
    updateFooter();
    toast('Jogo encerrado.', 'ok');
  } catch (e) {
    const msg = typeof e === 'string' ? e : (e && e.message ? e.message : String(e));
    toast(msg, 'err');
    await refreshGameRunning();
  } finally {
    if (btn) btn.disabled = false;
  }
}

async function playGame() {
  if (gameRunning) { await endGame(); return; }
  if (!isReady()) { setPage('overview'); return; }
  const btn = document.getElementById('btnPlay');
  if (btn && btn.disabled) return;
  const launch = document.querySelector('.hero .launch');
  if (launch) { launch.disabled = true; launch.textContent = t('Abrindo o jogo…'); }
  if (btn) { btn.disabled = true; }
  try {
    const saved = await saveNow(false);
    if (!saved) return;
    if (!state.gameDir || !state.status || state.status.gameExeState !== 'ok') {
      toast('Escolha a pasta do jogo com game_scarlett_master.exe antes de jogar.', 'warn');
      setPage('game');
      return;
    }
    lastLaunchError = '';
    const msg = await invoke('launch', { mode: 'normal' });
    toast(msg, 'ok');
    setTimeout(refreshGameRunning, 700);
    if (pref('close_on_play', 'off') === 'on') {
      setTimeout(() => { try { getWindow().close(); } catch {} }, 700);
    }
  } catch (e) {
    const msg = typeof e === 'string' ? e : e.message || String(e);
    lastLaunchError = msg;
    if (currentPage === 'overview') renderPage();
    else toast(msg, 'err');
    await refreshGameRunning();
  } finally {
    if (btn) btn.disabled = false;
    if (launch?.isConnected) renderPage();
  }
}

async function startBenchmark() {
  try {
    const saved = await saveNow(false);
    if (!saved) return;
    if (!state.gameDir || !state.status || state.status.gameExeState !== 'ok') {
      toast('Escolha a pasta do jogo antes do benchmark.', 'warn');
      setPage('game');
      return;
    }
    const n = Math.max(0, Math.min(86400, Math.round(Number(benchDuration) || 0)));
    benchDuration = n;
    const st = await invoke('benchmark_start', { durationSeconds: n, preset: currentPresetSummary() });
    benchStateCache = st;
    benchWasRunning = true;
    renderPage();
    toast(tr('Benchmark iniciado. O jogo vai abrir gravando.', 'Benchmark started. The game will open recording.'), 'ok');
    refreshGameRunning();
  } catch (e) { toast(typeof e === 'string' ? e : e.message || String(e), 'err'); }
}

async function replayBenchmark() {
  try {
    if (!benchSelectedRoute) {
      toast(tr('Escolha um benchmark gravado para reproduzir.', 'Choose a saved benchmark to replay.'), 'warn');
      return;
    }
    const saved = await saveNow(false);
    if (!saved) return;
    if (!state.gameDir || !state.status || state.status.gameExeState !== 'ok') {
      toast(tr('Escolha a pasta do jogo antes do benchmark.', 'Choose the game folder before running the benchmark.'), 'warn');
      setPage('game');
      return;
    }
    const st = await invoke('benchmark_replay', { route: Number(benchSelectedRoute), runs: benchRuns, warmup: benchWarmup, preset: currentPresetSummary() });
    benchStateCache = st;
    benchWasRunning = true;
    renderPage();
    toast(tr('Reprodução do benchmark iniciada.', 'Benchmark replay started.'), 'ok');
    refreshGameRunning();
  } catch (e) { toast(typeof e === 'string' ? e : e.message || String(e), 'err'); }
}

async function runVirageBenchmark() {
  try {
    const saved = await saveNow(false);
    if (!saved) return;
    if (!state.gameDir || !state.status || state.status.gameExeState !== 'ok') {
      toast(tr('Escolha a pasta do jogo antes do benchmark.', 'Choose the game folder before running the benchmark.'), 'warn');
      setPage('game');
      return;
    }
    const st = await invoke('benchmark_virage', {
      track: virageTrack,
      runs: virageVisual ? 1 : benchRuns,
      warmup: virageVisual ? false : benchWarmup,
      visual: virageVisual,
      preset: currentPresetSummary(),
    });
    benchStateCache = st;
    benchWasRunning = true;
    renderPage();
    toast(tr('VIrage iniciado: ', 'VIrage started: ') + virageTrack, 'ok');
    refreshGameRunning();
  } catch (e) { toast(typeof e === 'string' ? e : e.message || String(e), 'err'); }
}

async function compareVirageVideos() {
  try {
    const base = await dialogOpen({ directory: true, multiple: false, title: tr('Escolha a pasta do vídeo BASE (baseline)', 'Choose BASELINE video run folder') });
    if (!base) return;
    const cand = await dialogOpen({ directory: true, multiple: false, title: tr('Escolha a pasta do vídeo CANDIDATO', 'Choose CANDIDATE video run folder') });
    if (!cand) return;
    toast(tr('Comparando vídeos…', 'Comparing videos…'), 'ok');
    const res = await invoke('benchmark_virage_compare', {
      baseline: Array.isArray(base) ? String(base[0]) : String(base),
      candidate: Array.isArray(cand) ? String(cand[0]) : String(cand),
    });
    const zones = Object.entries(res.zones || {})
      .map(([k, z]) => `${k}: ${z.verdict} (SSIM ${z.meanSsim}, PSNR ${z.meanPsnrDb} dB, Nitidez ${z.sharpnessRatio}x)`)
      .join(' | ');
    toast(`${res.verdict}: ${zones}`, res.verdict === 'PASS' ? 'ok' : 'warn');
  } catch (e) { toast(typeof e === 'string' ? e : e.message || String(e), 'err'); }
}

async function doOpen(kind) {
  try {
    const path = await invoke('open_folder', { kind });
    void path;
  } catch (e) { toast(typeof e === 'string' ? e : e.message || String(e), 'err'); }
}

async function exportLogs() {
  try {
    const path = await invoke('export_logs_zip');
    toast(t('ZIP gerado: ') + `${path}`, 'ok');
  } catch (e) { toast(typeof e === 'string' ? e : e.message || String(e), 'err'); }
}

async function measureCacheNow() {
  try {
    cacheBytes = await invoke('measure_cache');
    updateCacheLabels();
    if (currentPage === 'tools') renderPage();
    toast(t('Cache de shaders: ') + `${fmtBytes(cacheBytes)}`, 'ok');
  } catch (e) { toast(String(e), 'err'); }
}

async function clearCacheNow() {
  const ok = await confirmModal({
    title: 'Limpar o cache de shaders?',
    message: locale === 'en' ? `This will delete ${cacheBytes == null ? "all cached files" : fmtBytes(cacheBytes) + " of cached files"}. Shaders will compile again next launch (10 minutes or more).` : `Serão apagados ${cacheBytes == null ? 'os arquivos' : fmtBytes(cacheBytes)} de cache. A próxima abertura compila todos os shaders de novo (10 minutos ou mais).`,
    confirmLabel: 'Limpar cache', danger: true,
  });
  if (!ok) return;
  try {
    await invoke('clear_cache');
    cacheBytes = await invoke('measure_cache');
    updateCacheLabels();
    renderPage();
    toast('Cache de shaders limpo.', 'ok');
  } catch (e) { toast(typeof e === 'string' ? e : e.message || String(e), 'err'); }
}

// ---------- Boot ----------
async function start() {
  const app = document.getElementById('app');
  app.innerHTML = '<div class="boot-screen"><div class="boot-card"><span class="spinner" style="border-color:rgba(255,121,72,.25);border-top-color:#ff7948"></span>' + t('Lendo a configuração do SANJAKE...') + '</div></div>';
  try {
    const boot = await invoke('bootstrap');
    state = boot;
    updateVersion = boot.version || '';
    updatePackaged = !!boot.packaged;
    updateCheck = 'idle';
    maps = {
      settingByKey: Object.fromEntries((boot.settingsDefs || []).map((d) => [d.key, d])),
      engineByKey: Object.fromEntries((boot.engineDefs || []).map((d) => [d.key, d])),
      runtimeByKey: Object.fromEntries((boot.runtimeDefs || []).map((d) => [d.key, d])),
      labelByKey: {},
    };
    for (const list of [boot.settingsDefs, boot.engineDefs, boot.runtimeDefs]) {
      for (const d of list || []) maps.labelByKey[d.key] = d;
    }
    for (const p of boot.storePacks || []) maps.labelByKey[p.key] = { ...p, choices: ['off', 'on'] };
    maps.labelByKey.console = { label: 'Console', choices: ['x', 's'] };
    maps.labelByKey.low_latency = { label: 'Baixa latência' };
    maps.labelByKey.frame_generation = { label: 'Geração de quadros' };
    initDerived();
    bootDOM();
    setPage('overview');
    updatePlayButton();
    if (pref('update_check', 'on') === 'on') startUpdateCheck();
    refreshGameRunning();
    refreshBenchmarkState();
    refreshBenchmarkList(false);
    setInterval(refreshGameRunning, 1000);
    setInterval(refreshBenchmarkState, 1000);
    invoke('measure_cache').then((b) => { cacheBytes = b; updateCacheLabels(); }).catch(() => {});
  } catch (e) {
    app.innerHTML = '';
    const msg = typeof e === 'string' ? e : e && e.message ? e.message : String(e);
    app.append(h('div', { class: 'boot-screen' }, h('div', { class: 'boot-card', style: 'flex-direction:column;max-width:620px;text-align:center;color:#ffb5bc' },
      h('strong', null, 'Não foi possível abrir o launcher SANJAKE'),
      h('span', { style: 'color:#a8a6b2;line-height:1.5' }, msg),
    )));
  }
}

window.addEventListener('DOMContentLoaded', start);
