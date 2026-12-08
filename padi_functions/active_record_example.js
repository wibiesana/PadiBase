export const config = {
  methods: ["GET", "POST", "PATCH", "DELETE"],
  rule: "authenticated",
  timeoutMs: 10000,
};

/**
 * Active Record CRUD example using `ctx.collection(...)`.
 *
 * Returns the exact same JSON response shape as PadiBase's built-in REST API
 * until you decide to customize the response yourself.
 *
 * Change `"users"` below to any collection in your database (e.g. `"customer"`, `"orders"`).
 *
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const model = ctx.collection("users");

  if (req.method === "GET") {
    if (req.query.id) {
      const row = model.getOne(req.query.id, { expand: req.query.expand });
      return row || ctx.error("Record not found", 404);
    }

    let query = model
      .sort(req.query.sort || "-id")
      .page(req.query.page || 1)
      .perPage(req.query.perPage || 30);

    if (req.query.filter) {
      query = query.where(req.query.filter);
    }

    // Native PadiBase paginated response: { page, perPage, totalItems, totalPages, items }
    return query.list();
  }

  if (req.method === "POST") {
    // Native PadiBase created record response
    const created = model.create(req.body);
    return ctx.json(created, 201);
  }

  if (req.method === "PATCH") {
    const id = req.body?.id ?? req.query.id;
    if (!id) return ctx.error("Field 'id' is required for update", 400);

    // Native PadiBase updated record response
    return model.update(id, req.body);
  }

  // DELETE
  const id = req.body?.id ?? req.query.id;
  if (!id) return ctx.error("Field 'id' is required for delete", 400);

  const res = model.delete(id);
  if (!res.deleted) {
    return ctx.error("Record not found", 404);
  }
  return res;
}
