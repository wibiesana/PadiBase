# PadiBase Server-Side Functions Guide (`padi_functions/`)

Each `.js` file in this folder is automatically hot-reloaded and exposed at `/api/fn/<filename>`.
See `padibase.d.ts` in this directory for exact API signatures and auto-generated database table interfaces.

## File Structure
```js
export const config = {
  methods: ["POST"],       // Allowed HTTP methods (default: ["GET", "POST"])
  rule: "authenticated",   // "public" | "authenticated" | "admin" | rule expression
  timeoutMs: 10000,        // Max execution time in ms (100 - 60000)
};

export default function handler(req, ctx) {
  return ctx.json({ ok: true });
}
```

## Important Runtime Notes
- `ctx.db.*` and `ctx.http.*` are **synchronous** inside PadiBase's embedded JS runtime (no `async`/`await` needed).
- Use `?` placeholders in SQL queries (`ctx.db.query("SELECT * FROM orders WHERE user_id = ?", [ctx.auth.id])`).
- Any uncaught `throw new Error(...)` inside `ctx.db.transaction((tx) => { ... })` automatically rolls back the entire transaction.

## Pattern 1: Atomic Multi-Table Transaction (`padi_functions/checkout.js`)
```js
export const config = { methods: ["POST"], rule: "authenticated" };

export default function handler(req, ctx) {
  const { items } = req.body || {};
  if (!Array.isArray(items) || items.length === 0) {
    return ctx.error("Cart items are required", 400);
  }

  const order = ctx.db.transaction((tx) => {
    let total = 0;
    for (const item of items) {
      const prod = tx.queryOne("SELECT id, price, stock FROM products WHERE id = ?", [item.product_id]);
      if (!prod || prod.stock < item.qty) {
        throw new Error(`Insufficient stock for product ${item.product_id}`);
      }
      total += prod.price * item.qty;
    }

    const res = tx.execute(
      "INSERT INTO orders (user_id, total, status) VALUES (?, ?, 'pending')",
      [ctx.auth.id, total]
    );
    const orderId = res.lastInsertId;

    for (const item of items) {
      tx.execute(
        "INSERT INTO order_items (order_id, product_id, qty) VALUES (?, ?, ?)",
        [orderId, item.product_id, item.qty]
      );
      tx.execute("UPDATE products SET stock = stock - ? WHERE id = ?", [item.qty, item.product_id]);
    }
    return { orderId, total };
  });

  return ctx.json(order, 201);
}
```

## Pattern 2: Multi-Query Dashboard (`padi_functions/dashboard.js`)
```js
export const config = { methods: ["GET"], rule: "authenticated" };

export default function handler(req, ctx) {
  const summary = ctx.db.queryOne("SELECT COUNT(*) AS total_orders, COALESCE(SUM(total), 0) AS revenue FROM orders");
  const recent = ctx.db.query("SELECT * FROM orders ORDER BY id DESC LIMIT 5");
  return ctx.json({ summary, recent });
}
```

## Pattern 3: Webhook Signature Verification (`padi_functions/webhook.js`)
```js
export const config = { methods: ["POST"], rule: "public" };

export default function handler(req, ctx) {
  const signature = req.headers["x-signature"] || "";
  const expected = ctx.crypto.hmacSha256(ctx.env("WEBHOOK_SECRET", "dev-secret"), JSON.stringify(req.body));
  if (signature !== expected) {
    return ctx.error("Invalid signature", 401);
  }
  return ctx.json({ received: true });
}
```
