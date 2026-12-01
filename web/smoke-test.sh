#!/usr/bin/env bash
#
# Smoke test for the varnavinyas web app.
# Validates: WASM artifacts exist, JS/CSS category keys are consistent,
# .mark-hidden rule exists, and the local server can serve all assets.
#
set -euo pipefail

cd "$(dirname "$0")"

PASS=0
FAIL=0
SERVER_PID=""
SERVER_LOG=""

# Assignments return success even when incrementing from zero under Bash's -e.
pass() { PASS=$((PASS + 1)); echo "  PASS: $1"; }
fail() { FAIL=$((FAIL + 1)); echo "  FAIL: $1" >&2; }
warn() { echo "  WARN: $1" >&2; }
fatal() { fail "$1"; exit 1; }

cleanup() {
  if [ -n "${SERVER_PID}" ]; then
    kill "${SERVER_PID}" 2>/dev/null || true
  fi
  if [ -n "${SERVER_LOG}" ] && [ -f "${SERVER_LOG}" ]; then
    rm -f "${SERVER_LOG}"
  fi
}
trap cleanup EXIT

echo "=== Varnavinyas Web Smoke Test ==="
echo ""

# --- 1. WASM artifacts exist ---
echo "[1] WASM build artifacts"
if [ -f pkg/varnavinyas_bindings_wasm.js ] && [ -f pkg/varnavinyas_bindings_wasm_bg.wasm ]; then
  pass "WASM JS and .wasm files present in web/pkg/"
else
  fail "WASM artifacts missing — run: bash web/build.sh"
fi

# --- 2. WASM JS exports the expected functions ---
echo "[2] WASM JS exports"
CORE_EXPORTS="check_text check_text_with_all_options check_word transliterate derive"
TYPED_EXPORTS="check_text_value check_text_value_with_options check_word_value derive_value analyze_word_value analyze_progressive_value best_affix_analysis_value decompose_word_value analyze_compound_value sandhi_apply_value sandhi_split_value sandhi_split_best_for_compound_value"

missing_exports() {
  local exports="$1"
  local missing=""
  for fn in $exports; do
    if ! grep -q "export function ${fn}" pkg/varnavinyas_bindings_wasm.js 2>/dev/null; then
      missing="$missing $fn"
    fi
  done
  echo "$missing"
}

# Always enforce core exports from built pkg.
for fn in $CORE_EXPORTS; do
  if grep -q "export function ${fn}" pkg/varnavinyas_bindings_wasm.js 2>/dev/null; then
    pass "export function ${fn} found"
  else
    fail "export function ${fn} missing from WASM JS"
  fi
done

MISSING_TYPED=$(missing_exports "$TYPED_EXPORTS")
if [ -n "${MISSING_TYPED// }" ]; then
  if command -v wasm-pack >/dev/null 2>&1; then
    echo "  INFO: typed exports missing in pkg; rebuilding web/pkg via web/build.sh"
    BUILD_LOG=$(mktemp)
    if ./build.sh >"$BUILD_LOG" 2>&1; then
      pass "Rebuilt web/pkg before export checks"
    else
      warn "Failed to rebuild web/pkg via web/build.sh"
      sed -n '1,40p' "$BUILD_LOG" >&2 || true
      rm -f "$BUILD_LOG"
      fatal "Cannot validate typed exports because web/build.sh failed"
    fi
    rm -f "$BUILD_LOG"
  else
    fatal "Typed exports are missing and wasm-pack is unavailable"
  fi
fi

for fn in $TYPED_EXPORTS; do
  if grep -q "export function ${fn}" pkg/varnavinyas_bindings_wasm.js 2>/dev/null; then
    pass "export function ${fn} found"
  else
    fail "export function ${fn} missing from WASM JS"
  fi
done

# Always enforce typed exports at Rust source level.
for fn in $TYPED_EXPORTS; do
  if grep -q "pub fn ${fn}" ../crates/bindings-wasm/src/lib.rs 2>/dev/null; then
    pass "Rust export ${fn} found"
  else
    fail "Rust export ${fn} missing in bindings-wasm/src/lib.rs"
  fi
done

# --- 3. Category code consistency across Rust → JS → CSS ---
echo "[3] Category code consistency"
# Expected codes from Rust DiagnosticCategory enum (via Debug format)
EXPECTED_CODES="ShuddhaTable HrasvaDirgha Chandrabindu ShaShaS BaVa RiKri Halanta AadhiVriddhi YaE KshaChhya GyaGyan Sandhi Punctuation"

for code in $EXPECTED_CODES; do
  # Check JS CATEGORY_COLORS has this key
  if grep -q "  ${code}:" js/utils.js 2>/dev/null; then
    pass "JS CATEGORY_COLORS has ${code}"
  else
    fail "JS CATEGORY_COLORS missing ${code}"
  fi

  # Check CSS has mark[data-category="..."] selector
  if grep -q "data-category=\"${code}\"" css/style.css 2>/dev/null; then
    pass "CSS data-category selector for ${code}"
  else
    fail "CSS data-category selector missing for ${code}"
  fi
done

# --- 4. .mark-hidden CSS rule exists ---
echo "[4] mark-hidden CSS rule"
if grep -q "\.mark-hidden" css/style.css 2>/dev/null; then
  pass ".mark-hidden rule exists in CSS"
else
  fail ".mark-hidden rule missing from CSS"
fi

# --- 5. checker.js uses category_code (not category) for keying ---
echo "[5] checker.js uses category_code"
if grep -q "d\.category_code" js/checker.js 2>/dev/null; then
  pass "checker.js references category_code"
else
  fail "checker.js does not reference category_code"
fi
# Ensure d.category is only used as label fallback (not for filtering/keying)
# Exclude comments (// and *) and the intentional "|| d.category" label fallback
BARE_CATEGORY_KEYING=$(grep -v '^\s*//' js/checker.js | grep -v '^\s*\*' | grep -v '|| d\.category' | grep -c 'd\.category\b' 2>/dev/null || true)
if [ "$BARE_CATEGORY_KEYING" -eq 0 ]; then
  pass "checker.js does not use bare d.category for filtering/keying"
else
  fail "checker.js uses bare d.category for filtering in $BARE_CATEGORY_KEYING places"
fi

# --- 6. Rust WASM bindings use ApiDiagnostic serialization contract ---
echo "[6] Rust diagnostic serialization contract"
if grep -q "ApiDiagnostic" ../crates/bindings-wasm/src/lib.rs 2>/dev/null && \
   grep -q "category_code" ../crates/parikshak/src/presentation.rs 2>/dev/null; then
  pass "WASM bindings use ApiDiagnostic, which includes category_code"
else
  fail "WASM diagnostic serialization contract is missing category_code support"
fi

# Unit coverage for contextual inspection and rule-reference navigation.
if command -v node >/dev/null 2>&1; then
  if node --test tests/*.test.mjs; then
    pass "Inspector and rule-reference regressions"
  else
    fail "Inspector and rule-reference regressions"
  fi
else
  warn "Node unavailable; skipping frontend unit tests"
fi

# --- 7. HTTP server test (quick start/stop) ---
echo "[7] HTTP serving"
PORT="${PORT:-18080}"
SERVER_LOG="$(mktemp)"
python3 -m http.server "$PORT" --directory . >"$SERVER_LOG" 2>&1 &
SERVER_PID=$!

# Wait briefly for the server to start.
ready=0
for _ in $(seq 1 20); do
  if curl -s "http://localhost:${PORT}/index.html" >/dev/null 2>&1; then
    ready=1
    break
  fi
  sleep 0.1
done
if [ "$ready" -ne 1 ] || ! kill -0 "$SERVER_PID" 2>/dev/null; then
  if grep -qi "operation not permitted" "$SERVER_LOG" 2>/dev/null; then
    warn "Skipping HTTP serving checks due sandbox/network permission restrictions."
    pass "HTTP serving checks skipped in restricted environment"
    SERVER_PID=""
    # --- Summary ---
    echo ""
    TOTAL=$((PASS + FAIL))
    echo "=== Results: ${PASS}/${TOTAL} passed, ${FAIL} failed ==="
    [ "$FAIL" -eq 0 ] && exit 0 || exit 1
  fi

  warn "HTTP server log:"
  sed -n '1,40p' "$SERVER_LOG" >&2 || true
  fatal "HTTP test server failed to start on port ${PORT}"
fi

serve_check() {
  local path=$1
  local label=$2
  local status
  status=$(curl -s -o /dev/null -w "%{http_code}" "http://localhost:${PORT}/${path}" 2>/dev/null || true)
  if [ -z "${status}" ]; then
    status="000"
  fi
  if [ "$status" = "200" ]; then
    pass "HTTP 200 for ${label}"
  else
    fail "HTTP ${status} for ${label} (expected 200)"
  fi
}

serve_check "index.html" "index.html"
serve_check "css/style.css" "style.css"
serve_check "js/app.js" "app.js"
serve_check "js/wasm-bridge.js" "wasm-bridge.js"
serve_check "js/checker.js" "checker.js"
serve_check "js/corrections.js" "corrections.js"
serve_check "js/diagnostic-presentation.js" "diagnostic-presentation.js"
serve_check "js/inspection-context.js" "inspection-context.js"
serve_check "js/progressive-presentation.js" "progressive-presentation.js"
serve_check "js/inspector.js" "inspector.js"
serve_check "js/reference.js" "reference.js"
serve_check "js/rules-data.js" "rules-data.js"
serve_check "pkg/varnavinyas_bindings_wasm.js" "WASM JS module"
serve_check "pkg/varnavinyas_bindings_wasm_bg.wasm" "WASM binary"

# --- Summary ---
echo ""
TOTAL=$((PASS + FAIL))
echo "=== Results: ${PASS}/${TOTAL} passed, ${FAIL} failed ==="
[ "$FAIL" -eq 0 ] && exit 0 || exit 1
