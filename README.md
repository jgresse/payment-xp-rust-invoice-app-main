# Payment XP — Rust Invoice App

A Rust invoice management REST API built with Axum + SQLx + SQLite.
This codebase is used for Rust engineer interviews — it contains intentional bugs candidates must find and fix. See [MISTAKES.md](./MISTAKES.md) for the full list.

## Run locally

**Prerequisites:** Rust 1.85+ and Cargo installed.

```bash
cargo run
```

## Run with Docker

```bash
docker compose up --build
```

Once running, the app is available at **http://localhost:8080**.

## Run tests

Unit/integration tests (intentionally bad assertions — see MISTAKES.md):

```bash
cargo test
```

End-to-end smoke test against a running server (requires `curl` and `jq`):

```bash
./test.sh
```

---

## Web UI

A minimal browser UI is served directly by the app at **http://localhost:8080**.

| Page | URL | Description |
|------|-----|-------------|
| Invoice list | `http://localhost:8080/` | All invoices with live search and status filter |
| Invoice detail | `http://localhost:8080/invoice.html?id=<uuid>` | Overview, line items, payments & refunds |

The list page links to the detail page — just click any row.

Static files are served from the `static/` directory via `tower-http::ServeDir`.

---

## REST API

All endpoints are under `/api/invoices`. Requests and responses use JSON.

| Method | Path | Description |
|--------|------|-------------|
| POST | /api/invoices | Create invoice |
| GET | /api/invoices | List all invoices |
| GET | /api/invoices/:id | Get invoice by ID |
| GET | /api/invoices/number/:number | Get by invoice number |
| GET | /api/invoices/search?customerName= | Search by customer name |
| GET | /api/invoices/status/:status | Filter by status |
| PUT | /api/invoices/:id | Update invoice |
| DELETE | /api/invoices/:id | Delete invoice |
| POST | /api/invoices/:id/line-items | Add line item |
| PUT | /api/invoices/:id/line-items/:item_id | Update line item |
| DELETE | /api/invoices/:id/line-items/:item_id | Delete line item |
| POST | /api/invoices/:id/pay | Pay invoice |
| POST | /api/invoices/:id/refund | Refund invoice |
| GET | /metrics | Prometheus metrics |

### Quick example

```bash
# Create an invoice
curl -X POST http://localhost:8080/api/invoices \
  -H "Content-Type: application/json" \
  -d '{
    "invoice_number": "INV-001",
    "customer_name": "Acme Corp",
    "customer_email": "billing@acme.com",
    "line_items": [
      { "description": "Widget", "quantity": 3, "unit_price": 10.00 }
    ]
  }'

# List invoices
curl http://localhost:8080/api/invoices

# Pay an invoice
curl -X POST http://localhost:8080/api/invoices/<id>/pay \
  -H "Content-Type: application/json" \
  -d '{ "amount": 30.00, "reference": "WIRE-001" }'
```

---

## Project structure

```
├── src/
│   ├── main.rs                  # Entrypoint, server startup
│   ├── config.rs                # Environment-based config
│   ├── errors.rs                # AppError + IntoResponse
│   ├── metrics.rs               # Prometheus exporter init
│   ├── router.rs                # Route definitions + static file serving
│   ├── models/                  # Request/response structs (Invoice, LineItem, Payment)
│   ├── db/                      # SQLx repository functions
│   ├── services/                # Business logic (InvoiceService)
│   ├── handlers/                # Axum handler functions
│   └── clients/                 # PayPal HTTP client
├── static/
│   ├── index.html               # Invoice list UI
│   └── invoice.html             # Invoice detail UI
├── migrations/
│   └── 0001_create_tables.sql   # SQLite schema
├── tests/
│   └── invoice_tests.rs         # Integration tests
├── test.sh                      # End-to-end curl smoke test
├── Dockerfile
├── docker-compose.yml
├── MISTAKES.md                  # Full list of intentional bugs
└── task-rust.txt                # Original prompt used to generate this app
```
