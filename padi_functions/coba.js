export const config = {
  methods: ["GET"],
  rule: "public",
  timeoutMs: 10000,
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  ctx.log("Called with method:", req.method);


  const res = ctx.db.execute("INSERT INTO items (code, name, stock) VALUES (?, ?, ?)", [req.body?.code, req.body?.name, req.body?.stock]);


  return ctx.json({
    ok: true,
    query: req.query,
    body: req.body,
    data: rows 
  });
}
