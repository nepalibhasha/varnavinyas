/**
 * Debounce a function by the given delay in milliseconds.
 */
export function debounce(fn, delay) {
  let timer;
  return (...args) => {
    clearTimeout(timer);
    timer = setTimeout(() => fn(...args), delay);
  };
}

/**
 * Extract the Devanagari word at a given cursor position, with start/end indices.
 * ZWNJ and ZWJ belong to the word (संसद्‌मा, गर्‍यो).
 */
export function getWordAtCursor(text, pos) {
  if (!text || pos < 0 || pos > text.length) return null;
  const isDevanagariWord = (c) => {
    if (!c) return false;
    const cp = c.charCodeAt(0);
    return (cp >= 0x0900 && cp <= 0x0963) || cp === 0x200c || cp === 0x200d;
  };
  let start = pos;
  let end = pos;
  while (start > 0 && isDevanagariWord(text[start - 1])) start--;
  while (end < text.length && isDevanagariWord(text[end])) end++;
  if (start === end) return null;
  return { word: text.slice(start, end), start, end };
}

/**
 * Escape HTML special characters to prevent XSS.
 */
export function escapeHtml(str) {
  const div = document.createElement('div');
  div.textContent = str;
  return div.innerHTML
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

/**
 * Map stable category_code values (Rust enum variant names) to CSS custom properties.
 */
export const CATEGORY_COLORS = {
  ShuddhaTable: 'var(--cat-shuddha-table)',
  HrasvaDirgha: 'var(--cat-hrasva-dirgha)',
  Chandrabindu: 'var(--cat-chandrabindu)',
  ShaShaS: 'var(--cat-sha-sha-s)',
  BaVa: 'var(--cat-ba-va)',
  RiKri: 'var(--cat-ri-kri)',
  Halanta: 'var(--cat-halanta)',
  AadhiVriddhi: 'var(--cat-aadhi-vriddhi)',
  YaE: 'var(--cat-ya-e)',
  KshaChhya: 'var(--cat-ksha-chhya)',
  GyaGyan: 'var(--cat-gya-gyan)',
  Sandhi: 'var(--cat-sandhi)',
  Punctuation: 'var(--cat-punctuation)',
};

/**
 * Human-readable origin labels keyed by origin code.
 */
export const ORIGIN_LABELS = {
  tatsam: 'तत्सम',
  tadbhav: 'तद्भव',
  deshaj: 'देशज',
  aagantuk: 'आगन्तुक',
};

/**
 * Human-readable category labels keyed by category_code.
 */
export const CATEGORY_LABELS = {
  ShuddhaTable: 'शुद्ध/अशुद्ध',
  HrasvaDirgha: 'ह्रस्व/दीर्घ',
  Chandrabindu: 'चन्द्रबिन्दु',
  ShaShaS: 'श/ष/स',
  BaVa: 'ब/व',
  RiKri: 'ऋ/कृ',
  Halanta: 'हलन्त',
  AadhiVriddhi: 'आदिवृद्धि',
  YaE: 'य/ए',
  KshaChhya: 'क्ष/छ',
  GyaGyan: 'ज्ञ/ग्य',
  Sandhi: 'सन्धि',
  Punctuation: 'चिह्न',
};
