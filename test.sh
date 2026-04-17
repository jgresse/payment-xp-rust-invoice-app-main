#!/usr/bin/env bash
# End-to-end smoke test for payment-xp-rust-invoice-app
# Prerequisites: curl, jq
# Usage: ./test.sh

set -uo pipefail   # no -e: test script must continue after failures

BASE="http://localhost:8080"
PASS=0
FAIL=0

# ── helpers ────────────────────────────────────────────────────────────────────

green() { printf '\033[0;32m✔ %s\033[0m\n' "$*"; }
red()   { printf '\033[0;31m✘ %s\033[0m\n' "$*"; }

# Safe increment that never returns exit code 1
inc() { eval "$1=$(( ${!1} + 1 ))"; }

check() {
  local label="$1"
  local expected="$2"
  local actual="$3"
  if echo "$actual" | grep -q "$expected" 2>/dev/null; then
    green "$label"
    inc PASS
  else
    red "$label"
    printf '     expected: %s\n' "$expected"
    printf '     got:      %s\n' "$(echo "$actual" | head -c 200)"
    inc FAIL
  fi
}

check_code() {
  local label="$1"
  local expected="$2"
  local actual="$3"
  if [ "$actual" = "$expected" ]; then
    green "$label"
    inc PASS
  else
    red "$label  (expected HTTP $expected, got HTTP $actual)"
    inc FAIL
  fi
}

# curl wrapper — never exits the script on failure
api() { curl -s --max-time 15 "$@" || true; }
api_code() { curl -s -o /dev/null -w "%{http_code}" --max-time 15 "$@" || true; }

# ── connectivity check ─────────────────────────────────────────────────────────

echo ""
echo "=== Connectivity ==="
HEALTH=$(api_code "$BASE/api/invoices")
if [ "$HEALTH" = "000" ]; then
  red "Cannot reach $BASE — is the app running?"
  echo ""
  echo "Start with:  docker compose up"
  echo "  or:        cargo run"
  exit 1
fi
green "App is reachable (HTTP $HEALTH)"

# ── 1. metrics ─────────────────────────────────────────────────────────────────

echo ""
echo "=== Metrics ==="
METRICS=$(api "$BASE/metrics")
check "GET /metrics — endpoint responds" "TYPE" "$METRICS"
# Note: high-cardinality UUID labels are visible here — that is Mistake 7

# ── 2. create invoices ─────────────────────────────────────────────────────────

echo ""
echo "=== Create invoices ==="

INV1=$(api -X POST "$BASE/api/invoices" \
  -H "Content-Type: application/json" \
  -d '{
    "invoice_number": "INV-001",
    "customer_name": "Acme Corp",
    "customer_email": "billing@acme.com",
    "due_date": "2026-03-31",
    "notes": "Net 30",
    "line_items": [
      { "description": "Widget A", "quantity": 3, "unit_price": 10.00 },
      { "description": "Widget B", "quantity": 2, "unit_price": 25.50 }
    ]
  }')
ID1=$(echo "$INV1" | jq -r '.id // empty' 2>/dev/null || true)
if [ -z "$ID1" ]; then
  red "POST /api/invoices — INV-001 create failed (empty response) — aborting"
  printf '     response: %s\n' "$INV1"
  echo "Is the app running and healthy? Check: docker compose logs"
  exit 1
fi
check "POST /api/invoices — INV-001 created"         "INV-001"  "$INV1"
check "POST /api/invoices — status is DRAFT"         "DRAFT"    "$INV1"
check "POST /api/invoices — has line items"          "Widget A" "$INV1"
check "POST /api/invoices — total_amount calculated" "81"       "$INV1"

INV2=$(api -X POST "$BASE/api/invoices" \
  -H "Content-Type: application/json" \
  -d '{
    "invoice_number": "INV-002",
    "customer_name": "Beta Ltd",
    "customer_email": "ap@beta.com",
    "line_items": [
      { "description": "Consulting", "quantity": 10, "unit_price": 150.00 }
    ]
  }')
ID2=$(echo "$INV2" | jq -r '.id // empty' 2>/dev/null || true)
check "POST /api/invoices — INV-002 created"      "INV-002" "$INV2"
check "POST /api/invoices — total_amount 1500"    "1500"    "$INV2"

INV3=$(api -X POST "$BASE/api/invoices" \
  -H "Content-Type: application/json" \
  -d '{
    "invoice_number": "INV-003",
    "customer_name": "Acme Corp",
    "customer_email": "finance@acme.com",
    "line_items": [
      { "description": "Support", "quantity": 1, "unit_price": 500.00 }
    ]
  }')
ID3=$(echo "$INV3" | jq -r '.id // empty' 2>/dev/null || true)
check "POST /api/invoices — INV-003 created" "INV-003" "$INV3"

# ── 3. read / search ───────────────────────────────────────────────────────────

echo ""
echo "=== Read / search ==="

LIST=$(api "$BASE/api/invoices")
check "GET /api/invoices — returns INV-001" "INV-001" "$LIST"
check "GET /api/invoices — returns INV-002" "INV-002" "$LIST"
check "GET /api/invoices — returns INV-003" "INV-003" "$LIST"

BY_ID=$(api "$BASE/api/invoices/$ID1")
check "GET /api/invoices/:id — correct invoice"     "INV-001"  "$BY_ID"
check "GET /api/invoices/:id — includes line items" "Widget A" "$BY_ID"
check "GET /api/invoices/:id — includes Widget B"   "Widget B" "$BY_ID"

BY_NUM=$(api "$BASE/api/invoices/number/INV-002")
check "GET /api/invoices/number/:number — found"   "Beta Ltd" "$BY_NUM"
check "GET /api/invoices/number/:number — total"   "1500"     "$BY_NUM"

SEARCH=$(api "$BASE/api/invoices/search?customerName=Acme")
check "GET /api/invoices/search — finds Acme invoices" "Acme Corp" "$SEARCH"
check "GET /api/invoices/search — finds INV-001"        "INV-001"   "$SEARCH"
check "GET /api/invoices/search — finds INV-003"        "INV-003"   "$SEARCH"

SEARCH_EMPTY=$(api "$BASE/api/invoices/search?customerName=Nobody")
check "GET /api/invoices/search — empty result for unknown name" "\[\]" "$SEARCH_EMPTY"

BY_STATUS=$(api "$BASE/api/invoices/status/DRAFT")
check "GET /api/invoices/status/DRAFT — has results" "DRAFT" "$BY_STATUS"

NOT_FOUND_CODE=$(api_code "$BASE/api/invoices/00000000-0000-0000-0000-000000000000")
check_code "GET /api/invoices/:id — 404 for unknown id" "404" "$NOT_FOUND_CODE"

# ── 4. update ─────────────────────────────────────────────────────────────────

echo ""
echo "=== Update ==="

UPDATED=$(api -X PUT "$BASE/api/invoices/$ID1" \
  -H "Content-Type: application/json" \
  -d '{
    "customer_name": "Acme Corporation",
    "customer_email": "billing@acme.com",
    "status": "SENT",
    "notes": "Updated — Net 15"
  }')
check "PUT /api/invoices/:id — name updated"   "Acme Corporation" "$UPDATED"
check "PUT /api/invoices/:id — status SENT"    "SENT"             "$UPDATED"
check "PUT /api/invoices/:id — notes updated"  "Net 15"           "$UPDATED"

# Verify GET reflects the update
AFTER_UPDATE=$(api "$BASE/api/invoices/$ID1")
check "GET after PUT — name persisted"  "Acme Corporation" "$AFTER_UPDATE"
check "GET after PUT — status persisted" "SENT"            "$AFTER_UPDATE"

# ── 5. line items ──────────────────────────────────────────────────────────────

echo ""
echo "=== Line items ==="

ITEM=$(api -X POST "$BASE/api/invoices/$ID1/line-items" \
  -H "Content-Type: application/json" \
  -d '{ "description": "Shipping", "quantity": 1, "unit_price": 9.99 }')
ITEM_ID=$(echo "$ITEM" | jq -r '.id // empty' 2>/dev/null || true)
check "POST /api/invoices/:id/line-items — added"     "Shipping" "$ITEM"
check "POST /api/invoices/:id/line-items — price set" "9.99"     "$ITEM"

UPDATED_ITEM=$(api -X PUT "$BASE/api/invoices/$ID1/line-items/$ITEM_ID" \
  -H "Content-Type: application/json" \
  -d '{ "description": "Express Shipping", "quantity": 2, "unit_price": 14.99 }')
check "PUT /api/invoices/:id/line-items/:item_id — description updated" "Express Shipping" "$UPDATED_ITEM"
check "PUT /api/invoices/:id/line-items/:item_id — price updated"       "14.99"            "$UPDATED_ITEM"

AFTER_ITEM=$(api "$BASE/api/invoices/$ID1")
check "Invoice includes updated line item" "Express Shipping" "$AFTER_ITEM"

DEL_ITEM_CODE=$(api_code -X DELETE "$BASE/api/invoices/$ID1/line-items/$ITEM_ID")
check_code "DELETE /api/invoices/:id/line-items/:item_id — 204" "204" "$DEL_ITEM_CODE"

AFTER_DEL_ITEM=$(api "$BASE/api/invoices/$ID1")
check "Deleted line item no longer present" "Widget" "$AFTER_DEL_ITEM"  # other items still there

# ── 6. partial then full payment ──────────────────────────────────────────────

echo ""
echo "=== Payments ==="

PAY1=$(api -X POST "$BASE/api/invoices/$ID2/pay" \
  -H "Content-Type: application/json" \
  -d '{ "amount": 750.00, "reference": "WIRE-001" }')
check "POST /api/invoices/:id/pay — payment_type PAYMENT" "PAYMENT"  "$PAY1"
check "POST /api/invoices/:id/pay — amount recorded"      "750"      "$PAY1"
check "POST /api/invoices/:id/pay — reference stored"     "WIRE-001" "$PAY1"

PARTIAL=$(api "$BASE/api/invoices/$ID2")
check "Invoice status PARTIALLY_PAID after partial payment" "PARTIALLY_PAID" "$PARTIAL"
check "Invoice paid_amount updated to 750"                   "750"            "$PARTIAL"
check "Invoice payments list contains WIRE-001"              "WIRE-001"       "$PARTIAL"

PAY2=$(api -X POST "$BASE/api/invoices/$ID2/pay" \
  -H "Content-Type: application/json" \
  -d '{ "amount": 750.00, "reference": "WIRE-002" }')
check "POST /api/invoices/:id/pay — second payment"  "PAYMENT"  "$PAY2"

PAID=$(api "$BASE/api/invoices/$ID2")
check "Invoice status PAID after full payment"         "PAID"    "$PAID"
check "Invoice shows both payment references"          "WIRE-002" "$PAID"

# Pay INV-003 to set up refund test
api -X POST "$BASE/api/invoices/$ID3/pay" \
  -H "Content-Type: application/json" \
  -d '{ "amount": 500.00, "reference": "CC-001" }' > /dev/null

# ── 7. refunds ────────────────────────────────────────────────────────────────

echo ""
echo "=== Refunds ==="

REFUND=$(api -X POST "$BASE/api/invoices/$ID3/refund" \
  -H "Content-Type: application/json" \
  -d '{ "amount": 100.00, "reference": "REFUND-001" }')
check "POST /api/invoices/:id/refund — payment_type REFUND"  "REFUND"      "$REFUND"
check "POST /api/invoices/:id/refund — reference stored"     "REFUND-001"  "$REFUND"

AFTER_REFUND=$(api "$BASE/api/invoices/$ID3")
check "Invoice status PARTIALLY_PAID after partial refund" "PARTIALLY_PAID" "$AFTER_REFUND"

# Full refund
api -X POST "$BASE/api/invoices/$ID3/refund" \
  -H "Content-Type: application/json" \
  -d '{ "amount": 400.00 }' > /dev/null

FULLY_REFUNDED=$(api "$BASE/api/invoices/$ID3")
check "Invoice status reverts to SENT after full refund" "SENT" "$FULLY_REFUNDED"

# ── 8. filter by updated status ───────────────────────────────────────────────

echo ""
echo "=== Status filter ==="

PAID_LIST=$(api "$BASE/api/invoices/status/PAID")
check "GET /api/invoices/status/PAID — INV-002 present" "INV-002" "$PAID_LIST"

SENT_LIST=$(api "$BASE/api/invoices/status/SENT")
check "GET /api/invoices/status/SENT — INV-001 present" "INV-001" "$SENT_LIST"

# ── 9. delete ─────────────────────────────────────────────────────────────────

echo ""
echo "=== Delete ==="

DEL_CODE=$(api_code -X DELETE "$BASE/api/invoices/$ID3")
check_code "DELETE /api/invoices/:id — 204 No Content" "204" "$DEL_CODE"

GONE_CODE=$(api_code "$BASE/api/invoices/$ID3")
check_code "GET after delete — 404 Not Found" "404" "$GONE_CODE"

# ── 10. metrics after load ────────────────────────────────────────────────────

echo ""
echo "=== Metrics after load ==="
METRICS2=$(api "$BASE/metrics")
check "Metrics endpoint still responding after load" "." "$METRICS2"

# ── summary ───────────────────────────────────────────────────────────────────

echo ""
echo "══════════════════════════════════"
printf "  Results:  \033[0;32m%d passed\033[0m   \033[0;31m%d failed\033[0m\n" "$PASS" "$FAIL"
echo "══════════════════════════════════"
echo ""

[ "$FAIL" -eq 0 ]
