# PadiBase Server-Side JS Functions (`padi_functions/`)

Each `.js` file in `padi_functions/` is automatically **hot-reloaded**, pre-compiled in an in-memory worker pool, and exposed at `/api/fn/<filename>`.
See `../padi_functions/padibase.d.ts` for exact API signatures and auto-generated database table interfaces.

---

## File Structure & IDE Autocomplete

```js
export const config = {
  methods: ["POST"],       // Allowed HTTP methods (default: ["GET", "POST"])
  rule: '@request.auth.id != ""',   // See roles.md for Auth Rules
  timeoutMs: 10000,        // Max execution time in ms (100 - 60000)
  // route: "/api/custom-path/:id", // Optional: expose at a custom route or override a built-in route
  // description: "Short summary",  // Optional: shown in Dashboard & API exports
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  return ctx.json({ ok: true });
}
```

### Runtime Notes
- **Active Record (`ctx.table(name)`)** is the recommended way for CRUD: it uses PadiBase's native record engine (auto IDs, schema defaults, timestamps, relations), returns the **exact same JSON shape as PadiBase's built-in REST API** (`PaginatedRecords` / full `Record`), and **automatically broadcasts Realtime SSE events** when `realtime` is enabled on the table (mutations inside `ctx.db.transaction(...)` broadcast only after commit). Pass `{ realtime: true }` or `{ realtime: false }` in `create`/`update`/`save`/`delete` options (or chain `.realtime(true/false)`) to override the table setting per call.
- **Route Overrides (`config.route`)**: set `route: "/api/collections/sales/records"` or `route: "/api/sales/:id"` to handle custom URLs or override built-in REST routes; matched path segments are available in `req.params`.
- **Paginated SQL (`ctx.db.paginate(sql, params, { page, perPage })`)**: automatically strips any trailing `LIMIT`/`OFFSET`, counts `totalItems`/`totalPages`, and returns `{ page, perPage, totalItems, totalPages, items }`.
- `ctx.db.*`, `ctx.table(name).*`, and `ctx.http.*` are **synchronous** inside PadiBase's embedded JS runtime (no `async`/`await` needed).
- Always use `?` placeholders in raw SQL queries (`ctx.db.query("SELECT * FROM sales WHERE customer_id = ?", [req.query.customer_id])`).
- Any uncaught `throw new Error(...)` inside `ctx.db.transaction((tx) => { ... })` automatically rolls back the entire transaction (both raw SQL and `tx.table(...)`) and discards queued realtime events.

---

## Examples

> **Note (Internal CRUD vs JS Function):** If you only need standard single-table CRUD (`/api/<table>` and `/api/<table>/:id`) without custom validation, side effects, or multi-table logic, **prefer PadiBase's built-in Rust REST API** — it requires zero custom code, enforces your collection access rules & field projections natively, and automatically broadcasts Realtime SSE. The CRUD patterns below (`Pattern 0`, `0B`, `0C`) are **reference examples** for when you need to customize, filter, transform, or wrap CRUD inside custom JS logic.

### Pattern 0: Active Record CRUD with Native PadiBase Responses (`padi_functions/customer.js`)
```js
export const config = { methods: ["GET", "POST", "PATCH", "DELETE"], rule: '@request.auth.id != ""', timeoutMs: 10000 };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const customers = ctx.table("customer");

  if (req.method === "GET") {
    if (req.query.id) {
      const item = customers.getOne(req.query.id);
      return item || ctx.error("Customer not found", 404);
    }
    return customers
      .where(req.query.q ? `name LIKE '%${req.query.q}%'` : "")
      .sort("-id")
      .page(req.query.page || 1)
      .perPage(req.query.perPage || 30)
      .list();
  }

  if (req.method === "POST") {
    const created = customers.create(req.body);
    return ctx.json(created, 201);
  }

  if (req.method === "PATCH") {
    return customers.update(req.body?.id ?? req.query.id, req.body);
  }

  if (req.method === "DELETE") {
    return customers.delete(req.body?.id ?? req.query.id);
  }
}
```

### Pattern 0B: Standard Raw SQL CRUD (Without Active Record) (`padi_functions/items_raw.js`)
Use `ctx.db.query`, `ctx.db.queryOne`, `ctx.db.paginate`, and `ctx.db.execute` directly when you want full SQL control without Active Record (`ctx.collection`).
```js
export const config = {
  methods: ["GET", "POST", "PATCH", "DELETE"],
  rule: '@request.auth.id != ""',
  timeoutMs: 10000,
  description: "Standard Raw SQL CRUD without Active Record",
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  if (req.method === "GET") {
    if (req.query.id) {
      const item = ctx.db.queryOne(
        "SELECT id, code, name, stock, buy_price, sell_price FROM items WHERE id = ?",
        [req.query.id]
      );
      return item ? ctx.json(item) : ctx.error("Item not found", 404);
    }

    const q = (req.query.q || "").trim();
    const whereSql = q ? "WHERE name LIKE ? OR code LIKE ?" : "";
    const params = q ? [`%${q}%`, `%${q}%`] : [];
    return ctx.db.paginate(
      `SELECT id, code, name, stock, buy_price, sell_price FROM items ${whereSql} ORDER BY name ASC`,
      params,
      { page: Number(req.query.page || 1), perPage: Number(req.query.perPage || 20) }
    );
  }

  if (req.method === "POST") {
    const { code, name, stock = 0, buy_price = 0, sell_price = 0 } = req.body || {};
    if (!code || !name) return ctx.error("code and name are required", 400);

    const id = ctx.crypto.uuid().replace(/-/g, "").slice(0, 15);
    ctx.db.execute(
      "INSERT INTO items (id, code, name, stock, buy_price, sell_price) VALUES (?, ?, ?, ?, ?, ?)",
      [id, code, name, Number(stock), Number(buy_price), Number(sell_price)]
    );
    const created = ctx.db.queryOne("SELECT * FROM items WHERE id = ?", [id]);
    return ctx.json(created, 201);
  }

  if (req.method === "PATCH") {
    const id = req.body?.id ?? req.query.id;
    if (!id) return ctx.error("id is required", 400);

    const { name, stock, sell_price } = req.body || {};
    const res = ctx.db.execute(
      "UPDATE items SET name = COALESCE(?, name), stock = COALESCE(?, stock), sell_price = COALESCE(?, sell_price) WHERE id = ?",
      [name ?? null, stock ?? null, sell_price ?? null, id]
    );
    if (res.rowsAffected === 0) return ctx.error("Item not found", 404);
    return ctx.json(ctx.db.queryOne("SELECT * FROM items WHERE id = ?", [id]));
  }

  if (req.method === "DELETE") {
    const id = req.body?.id ?? req.query.id;
    if (!id) return ctx.error("id is required", 400);

    const res = ctx.db.execute("DELETE FROM items WHERE id = ?", [id]);
    if (res.rowsAffected === 0) return ctx.error("Item not found", 404);
    return ctx.json({ deleted: true, id });
  }
}
```

### Pattern 0C: Separate Single-Purpose Endpoints (`GET`, `CREATE`, `UPDATE`, `DELETE`)

#### 1. GET List & Detail (`padi_functions/items_get_ar.js`)
```js
export const config = { methods: ["GET"], rule: '@request.auth.id != ""', timeoutMs: 10000 };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const items = ctx.table("items");
  if (req.query.id) {
    const row = items.getOne(req.query.id);
    return row || ctx.error("Item not found", 404);
  }
  return items
    .where(req.query.q ? `name LIKE '%${req.query.q}%'` : "")
    .sort("name")
    .page(Number(req.query.page || 1))
    .perPage(Number(req.query.perPage || 20))
    .list();
}
```

#### 2. CREATE (`padi_functions/items_create_ar.js`)
```js
export const config = { methods: ["POST"], rule: '@request.auth.id != ""', timeoutMs: 10000 };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const { code, name, stock = 0, buy_price = 0, sell_price = 0 } = req.body || {};
  if (!code || !name) return ctx.error("code and name are required", 400);

  const created = ctx.table("items").create({
    code,
    name,
    stock: Number(stock),
    buy_price: Number(buy_price),
    sell_price: Number(sell_price),
  });
  return ctx.json(created, 201);
}
```

#### 3. UPDATE (`padi_functions/items_update_ar.js`)
```js
export const config = { methods: ["PATCH", "PUT"], rule: '@request.auth.id != ""', timeoutMs: 10000 };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const id = req.params.id ?? req.body?.id ?? req.query.id;
  if (!id) return ctx.error("id is required", 400);

  const updated = ctx.table("items").update(id, req.body || {});
  return ctx.json(updated);
}
```

#### 4. DELETE (`padi_functions/items_delete_ar.js`)
```js
export const config = { methods: ["DELETE"], rule: '@request.auth.id != ""', timeoutMs: 10000 };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const id = req.params.id ?? req.body?.id ?? req.query.id;
  if (!id) return ctx.error("id is required", 400);

  const result = ctx.table("items").delete(id);
  return ctx.json(result);
}
```

### Pattern 1: Atomic Multi-Table Transaction (`padi_functions/checkout.js`)
```js
export const config = { methods: ["POST"], rule: '@request.auth.id != ""', timeoutMs: 10000 };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const { customer_id, invoice_number, payment_method = "cash", items = [] } = req.body || {};
  if (!Array.isArray(items) || items.length === 0) {
    return ctx.error("Cart items are required", 400);
  }

  const sale = ctx.db.transaction((tx) => {
    let subTotal = 0;
    const lineItems = [];

    for (const row of items) {
      const item = tx.queryOne("SELECT id, name, stock, sell_price FROM items WHERE id = ?", [row.item_id]);
      if (!item || item.stock < row.quantity) {
        throw new Error(`Insufficient stock for item #${row.item_id}`);
      }
      const lineSub = (item.sell_price * row.quantity) - Number(row.discount || 0);
      subTotal += lineSub;
      lineItems.push({ ...row, unit_price: item.sell_price, discount: Number(row.discount || 0), sub_total: lineSub });
    }

    const primary = tx.table("sales").create({
      invoice_number: invoice_number || `INV-${Date.now()}`,
      sale_data: new Date().toISOString().slice(0, 10),
      sub_total: subTotal,
      discount_amount: 0,
      tax_amount: 0,
      grand_total: subTotal,
      payment_method,
      status: "paid",
      customer_id: customer_id || null,
    });

    for (const line of lineItems) {
      tx.table("sale_items").create({
        sale_id: primary.id,
        item_id: line.item_id,
        quantity: line.quantity,
        unit_price: line.unit_price,
        discount: line.discount,
        sub_total: line.sub_total,
      });
      tx.execute("UPDATE items SET stock = stock - ? WHERE id = ?", [line.quantity, line.item_id]);
    }
    return primary;
  });

  return ctx.json(sale, 201);
}
```

### Pattern 2: Multi-Query Dashboard Analytics (`padi_functions/dashboard.js`)
```js
export const config = {
  methods: ["GET"],
  rule: '@request.auth.role = "admin"',
  timeoutMs: 10000,
  description: "Executive dashboard KPIs, daily chart, top items, and recent sales",
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const startDate = req.query.start_date || "2000-01-01";
  const endDate = req.query.end_date || "2099-12-31";

  const kpi = ctx.db.queryOne(
    `SELECT
       COUNT(*) AS total_transactions,
       COALESCE(SUM(grand_total), 0) AS total_revenue,
       COALESCE(AVG(grand_total), 0) AS avg_order_value
     FROM sales
     WHERE DATE(sale_data) BETWEEN ? AND ?`,
    [startDate, endDate]
  );

  const inventory = ctx.db.queryOne(
    "SELECT COUNT(*) AS total_items, SUM(CASE WHEN stock <= 10 THEN 1 ELSE 0 END) AS low_stock_items FROM items"
  );

  const daily_chart = ctx.db.query(
    `SELECT DATE(sale_data) AS day, COUNT(*) AS orders, COALESCE(SUM(grand_total), 0) AS revenue
     FROM sales
     WHERE DATE(sale_data) BETWEEN ? AND ?
     GROUP BY DATE(sale_data)
     ORDER BY day DESC
     LIMIT 30`,
    [startDate, endDate]
  );

  return ctx.json({
    range: { startDate, endDate },
    kpi: { ...kpi, ...inventory },
    daily_chart,
  });
}
```

### Pattern 3: Paginated Search & Filter (`padi_functions/search_sales.js`)
```js
export const config = { methods: ["GET"], rule: '@request.auth.id != ""' };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const page = Math.max(1, Number(req.query.page || 1));
  const perPage = Math.min(100, Math.max(1, Number(req.query.perPage || 20)));
  const status = req.query.status || "paid";

  return ctx.db.paginate(
    "SELECT id, invoice_number, sale_data, grand_total, payment_method, status, customer_id FROM sales WHERE status = ? ORDER BY sale_data DESC, id DESC",
    [status],
    { page, perPage }
  );
}
```

### Pattern 4: External HTTP Call / Payment Gateway (`padi_functions/create_payment.js`)
```js
export const config = { methods: ["POST"], rule: '@request.auth.id != ""', timeoutMs: 15000 };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const { sale_id, amount } = req.body || {};
  const resp = ctx.http.post("https://api.payment.example/charge", {
    headers: { Authorization: `Bearer ${ctx.env("PAYMENT_SECRET_KEY")}` },
    body: { sale_id, amount, customer_email: ctx.auth.email },
  });

  if (!resp.ok) {
    ctx.log("Payment error:", resp.status, resp.text);
    return ctx.error("Failed to create payment", 502);
  }
  return ctx.json(resp.body);
}
```

### Pattern 5: Webhook HMAC-SHA256 Verification (`padi_functions/webhook.js`)
```js
export const config = { methods: ["POST"], rule: "public" };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const signature = req.headers["x-signature"] || "";
  const expected = ctx.crypto.hmacSha256(ctx.env("WEBHOOK_SECRET", "dev-secret"), JSON.stringify(req.body || {}));
  if (signature !== expected) {
    return ctx.error("Invalid signature", 401);
  }
  ctx.db.execute("UPDATE sales SET status = 'paid' WHERE id = ?", [req.body?.sale_id]);
  return ctx.json({ received: true });
}
```

### Pattern 6: Scheduled Cron Job Function (`padi_functions/daily_cleanup.js`)
> **Direct In-Process Execution:** Cron jobs with `job_type: "function"` execute the JS file directly in-process via `execute_function` (no HTTP call to `/api/fn/...`). Configure via **UI (`Settings -> Cron & Tasks -> JS Function`)** or **CLI (`padiBase cron add "Daily Cleanup" -s "0 2 * * *" -t function --function "daily_cleanup.js"`)**. Set `rule: "admin"` or `rule: "locked"` to restrict HTTP access.
```js
export const config = { methods: ["POST"], rule: "admin" };

/**
 * Trigger via Settings -> Cron & Tasks (Job Type: JS Function).
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const res = ctx.db.execute("DELETE FROM sales WHERE status = 'draft' AND sale_data < date('now', '-30 days')", []);
  ctx.log("Cleaned old draft sales:", res.rowsAffected);
  return ctx.json({ deleted: res.rowsAffected });
}
```
