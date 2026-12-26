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
 * A Devanagari word. ZWNJ/ZWJ count only after consonant + halanta and before a
 * consonant or the end of the word, as in Rust's `orthographic_lookup_form`, so
 * the joiners in emoji are not words. Keep the VS Code `wordPattern` in step.
 */
const DEVANAGARI_WORD =
  /(?:[\u0915-\u0939\u0958-\u095F]\u094D[\u200C\u200D](?![\u0900-\u0914\u093A-\u0957\u0960-\u0963\u200C\u200D])|[\u0900-\u0963])+/g;

/**
 * Extract the Devanagari word at a given cursor position, with start/end indices.
 */
export function getWordAtCursor(text, pos) {
  if (!text || pos < 0 || pos > text.length) return null;
  for (const match of text.matchAll(DEVANAGARI_WORD)) {
    const start = match.index;
    const end = start + match[0].length;
    if (start > pos) break;
    if (pos <= end) return { word: match[0], start, end };
  }
  return null;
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
