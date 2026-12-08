export const config = {
  methods: ["GET", "POST"],
  rule: "public",
  timeoutMs: 10000,
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  ctx.log("Called with method:", req.method);
  return ctx.json({
    ok: true,
    query: req.query,
    body: req.body,
  });
}
