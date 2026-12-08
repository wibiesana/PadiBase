import{G as e,I as t,S as n,V as r,W as i,_ as a,b as o,c as ee,d as s,f as c,h as l,l as u,lt as d,m as f,t as te,tt as p,u as m,ut as h,v as g,x as _,z as v}from"./_plugin-vue_export-helper-BZe8o98W.js";import{t as ne}from"./QBtn-Ky1ZhBBP.js";import{a as re,n as ie,t as ae}from"./QCardSection-C6bxt56S.js";import{t as y}from"./ClosePopup-COG9NUrR.js";import{t as oe}from"./use-quasar-7OverWDC.js";import{t as se}from"./copy-to-clipboard-Ck4q4fKy.js";import{m as b}from"./index-CRic6zBZ.js";import{t as ce}from"./ConfirmDialog-DCwzYNx1.js";var le={class:`col row no-wrap overflow-hidden relative padi-bg-surface`},ue={class:`padi-sub-sidebar`},de={class:`padi-sub-header`},fe={class:`row items-center justify-between q-mb-sm`},pe={class:`row items-center no-wrap q-gutter-x-sm`},me={class:`row items-center no-wrap q-gutter-x-xs`},he={class:`tab-count-badge padi-badge-amber font-mono rounded-borders text-caption-10`},ge={class:`row items-center q-gutter-x-xs`},_e=[`disabled`],ve={class:`padi-search-wrap`},ye={class:`col overflow-auto q-pa-sm`},be={key:0,class:`text-center text-caption text-padi-dim q-py-lg`},xe={key:1,class:`text-center text-caption text-padi-dim q-py-lg`},Se=[`onClick`],Ce={class:`row items-center no-wrap q-gutter-x-sm ellipsis`},we={class:`ellipsis`},Te={class:`sub-item-title font-mono ellipsis`},Ee={class:`sub-item-sub text-padi-dim ellipsis text-caption-10`},De={class:`col column no-wrap overflow-hidden padi-bg-surface`},Oe={key:0,class:`col column items-center justify-center q-pa-xl text-center q-gutter-y-md`},x={class:`row items-center q-gutter-sm`},S=[`disabled`],C={class:`row items-center justify-between q-px-lg q-py-sm padi-border-b padi-bg-card shrink-0 q-gutter-sm`},w={class:`row items-center no-wrap q-gutter-x-sm ellipsis`},T={class:`font-mono text-weight-bold text-padi-main ellipsis`},ke={key:0,class:`padi-badge-rose font-mono rounded-borders text-caption-10`},Ae={class:`row items-center no-wrap q-gutter-x-xs`},je=[`disabled`],Me={class:`col row no-wrap overflow-hidden`},Ne={class:`col column no-wrap overflow-hidden q-pa-md`},Pe=[`onKeydown`],Fe={key:0,class:`fn-test-panel column no-wrap padi-border-l padi-bg-card overflow-hidden shrink-0`},Ie={class:`row items-center justify-between q-px-md q-py-sm padi-border-b shrink-0`},Le=[`disabled`],Re={class:`col scroll q-pa-md q-gutter-y-sm`},ze={class:`row q-col-gutter-sm`},Be={class:`col-4`},Ve={class:`col-8`},He=[`value`],Ue={key:0,class:`q-gutter-y-xs q-pt-xs padi-border-t`},We={class:`row items-center justify-between`},Ge={class:`row items-center q-gutter-x-xs`},Ke={class:`font-mono text-padi-dim text-caption-10`},qe={class:`q-pa-sm padi-bg-code padi-border text-emerald font-mono text-caption-11 rounded-borders overflow-auto`,style:{"max-height":`200px`,"white-space":`pre-wrap`,margin:`0`}},Je={key:0},Ye={class:`q-pa-sm padi-bg-code padi-border text-amber font-mono text-caption-11 rounded-borders overflow-auto`,style:{"max-height":`120px`,"white-space":`pre-wrap`,margin:`0`}},Xe={key:1,class:`q-pa-sm padi-bg-code padi-border text-rose font-mono text-caption-11 rounded-borders`},Ze={class:`row items-center justify-between q-px-lg q-py-md padi-border-b padi-bg-surface shrink-0`},Qe={class:`text-caption-10 text-padi-dim q-mt-xs`},$e={class:`font-mono text-emerald`},et={class:`q-gutter-y-xs`},E=[`onClick`],tt={class:`text-caption text-weight-bold text-padi-main`},nt={class:`text-caption-10 text-padi-dim`},rt={class:`row items-center justify-end q-px-lg q-py-md padi-border-t padi-bg-surface shrink-0 q-gutter-x-sm`},it={type:`button`,class:`padi-btn-outline rounded-borders`},at=[`disabled`],D=te({__name:`IndexPage`,setup(te){let D=oe(),O=p([]),k=p(!1),A=p(!1),j=p(``),M=p(``),N=p(``),P=p(``),F=p(!1),I=p(!0),L=p(!1),R=p(null),z=p(``),B=p({method:`POST`,queryRaw:`{}`,bodyRaw:`{}`}),V=p(!1),H=p(!1),U=p({name:``,template:`blank`}),W=[{id:`blank`,title:`Blank Handler`,desc:`Minimal GET/POST endpoint returning JSON`,code:`export const config = {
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
`},{id:`checkout`,title:`Multi-Table Transaction (Checkout)`,desc:`Atomic DB transaction across orders, order_items, and products`,code:`export const config = {
  methods: ["POST"],
  rule: "authenticated",
  timeoutMs: 10000,
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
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
        throw new Error("Insufficient stock for product #" + item.product_id);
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
`},{id:`dashboard`,title:`Dashboard Multi-Query`,desc:`Combine multiple SQL aggregations into a single JSON response`,code:`export const config = {
  methods: ["GET"],
  rule: "authenticated",
  timeoutMs: 10000,
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const summary = ctx.db.queryOne(
    "SELECT COUNT(*) AS total_orders, COALESCE(SUM(total), 0) AS revenue FROM orders"
  );
  const recent = ctx.db.query("SELECT * FROM orders ORDER BY id DESC LIMIT 10");

  return ctx.json({ summary, recent });
}
`},{id:`webhook`,title:`Webhook HMAC Verification`,desc:`Verify X-Signature HMAC-SHA256 before updating database`,code:`export const config = {
  methods: ["POST"],
  rule: "public",
  timeoutMs: 10000,
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const signature = req.headers["x-signature"] || "";
  const secret = ctx.env("WEBHOOK_SECRET", "dev-secret");
  const expected = ctx.crypto.hmacSha256(secret, JSON.stringify(req.body || {}));

  if (signature !== expected) {
    return ctx.error("Invalid webhook signature", 401);
  }

  ctx.log("Verified webhook payload");
  return ctx.json({ received: true });
}
`}],G=f(()=>{let e=j.value.trim().toLowerCase();return e?O.value.filter(t=>t.name.toLowerCase().includes(e)):O.value}),K=f(()=>N.value!==P.value);t(()=>{q()});async function q(){k.value=!0;try{let e=await b(`/api/functions`);O.value=Array.isArray(e)?e:e?.items||[],!M.value&&O.value.length>0&&await Y(O.value[0].name)}catch(e){D.notify({type:`negative`,message:e.message||`Failed to load functions`})}finally{k.value=!1}}function J(e){return String(e||``).split(`/`).map(e=>encodeURIComponent(e)).join(`/`)}async function Y(e){try{let t=await b(`/api/functions/${J(e)}`);M.value=t.name||e,N.value=t.code||``,P.value=N.value,R.value=null,z.value=``,Array.isArray(t.methods)&&t.methods.length>0&&(B.value.method=t.methods[0])}catch(e){D.notify({type:`negative`,message:e.message||`Failed to read function`})}}async function X(){if(M.value){F.value=!0;try{await b(`/api/functions/${J(M.value)}`,{method:`PUT`,body:{code:N.value}}),P.value=N.value,D.notify({type:`positive`,message:`Saved padi_functions/${M.value}.js`}),await q()}catch(e){D.notify({type:`negative`,message:e.message||`Failed to save function`})}finally{F.value=!1}}}function Z(){U.value={name:``,template:`blank`},V.value=!0}async function Q(){let e=U.value.name.trim();if(!e){D.notify({type:`warning`,message:`Please enter a function name`});return}let t=W.find(e=>e.id===U.value.template)||W[0];H.value=!0;try{let n=await b(`/api/functions`,{method:`POST`,body:{name:e,code:t.code}});V.value=!1,D.notify({type:`positive`,message:`Created padi_functions/${n.name||e}.js`}),await q(),await Y(n.name||e)}catch(e){D.notify({type:`negative`,message:e.message||`Failed to create function`})}finally{H.value=!1}}function ot(){if(!M.value)return;let e=M.value;D.dialog({component:ce,componentProps:{title:`Delete Server-Side Function`,message:`Permanently delete "padi_functions/${e}.js"?`,okLabel:`Delete`,variant:`danger`}}).onOk(()=>{st(e)})}async function st(e){try{await b(`/api/functions/${J(e)}`,{method:`DELETE`}),D.notify({type:`positive`,message:`Deleted ${e}.js`}),M.value=``,N.value=``,P.value=``,await q()}catch(e){D.notify({type:`negative`,message:e.message||`Failed to delete function`})}}async function $(){A.value=!0;try{await b(`/api/functions/sync-types`,{method:`POST`}),D.notify({type:`positive`,message:`Synced padi_functions/padibase.d.ts & AGENTS.md!`})}catch(e){D.notify({type:`negative`,message:e.message||`Failed to sync AI types`})}finally{A.value=!1}}async function ct(){if(!M.value)return;K.value&&await X();let e={},t=null;try{B.value.queryRaw.trim()&&(e=JSON.parse(B.value.queryRaw))}catch{D.notify({type:`warning`,message:`Query Params must be valid JSON`});return}try{B.value.bodyRaw.trim()&&(t=JSON.parse(B.value.bodyRaw))}catch{D.notify({type:`warning`,message:`Request Body must be valid JSON`});return}L.value=!0,R.value=null,z.value=``;try{let n=await b(`/api/functions/test/${J(M.value)}`,{method:`POST`,body:{method:B.value.method,query:e,body:t}});R.value=n}catch(e){z.value=e.message||`Execution failed`}finally{L.value=!1}}function lt(e){let t=e.target,n=t.selectionStart,r=t.selectionEnd;N.value=`${N.value.slice(0,n)}  ${N.value.slice(r)}`,requestAnimationFrame(()=>{t.selectionStart=t.selectionEnd=n+2})}function ut(){se(`/api/fn/${M.value}`).then(()=>D.notify({type:`positive`,message:`Endpoint path copied!`})).catch(()=>{})}function dt(e){try{return JSON.stringify(e,null,2)}catch{return String(e)}}return(t,f)=>(v(),g(`div`,le,[l(`aside`,ue,[l(`div`,de,[l(`div`,fe,[l(`div`,pe,[f[10]||=l(`div`,{class:`fn-icon-box row items-center justify-center padi-badge-amber rounded-borders`},[l(`i`,{class:`fa-solid fa-bolt text-caption-11`})],-1),l(`div`,null,[l(`div`,me,[f[8]||=l(`span`,{class:`fn-header-title text-weight-bolder text-uppercase text-padi-main text-caption-11`},` Functions `,-1),l(`span`,he,h(O.value.length),1)]),f[9]||=l(`div`,{class:`text-padi-dim text-caption-10`},`padi_functions/*.js`,-1)])]),l(`div`,ge,[l(`button`,{type:`button`,class:`padi-btn-outline rounded-borders text-caption-10`,style:{padding:`4px 7px`},title:`Regenerate padibase.d.ts & AGENTS.md`,disabled:A.value,onClick:$},[l(`i`,{class:d([`fa-solid fa-wand-magic-sparkles text-cyan`,{"fa-spin":A.value}])},null,2)],8,_e),l(`button`,{type:`button`,class:`padi-btn-emerald rounded-borders text-caption-10`,style:{padding:`4px 8px`},onClick:Z},[...f[11]||=[l(`i`,{class:`fa-solid fa-plus`},null,-1),l(`span`,null,`New`,-1)]])])]),l(`div`,ve,[f[12]||=l(`i`,{class:`fa-solid fa-magnifying-glass search-icon`},null,-1),e(l(`input`,{"onUpdate:modelValue":f[0]||=e=>j.value=e,type:`text`,placeholder:`Search functions...`,class:`padi-input rounded-borders`},null,512),[[u,j.value]])])]),l(`nav`,ye,[k.value&&O.value.length===0?(v(),g(`div`,be,` Loading functions... `)):G.value.length===0?(v(),g(`div`,xe,` No functions found. `)):a(``,!0),(v(!0),g(c,null,r(G.value,e=>(v(),g(`div`,{key:e.name,class:d([`padi-sub-item rounded-borders`,{"padi-sub-item-active":M.value===e.name}]),onClick:t=>Y(e.name)},[l(`div`,Ce,[f[13]||=l(`span`,{class:`sub-item-icon`},[l(`i`,{class:`fa-solid fa-bolt text-amber`})],-1),l(`div`,we,[l(`div`,Te,h(e.name)+`.js`,1),l(`div`,Ee,h(e.methods.join(`, `))+` • `+h(e.rule),1)])]),f[14]||=l(`span`,{class:`sub-item-badge rounded-borders`},`JS`,-1)],10,Se))),128))])]),l(`main`,De,[M.value?(v(),g(c,{key:1},[l(`div`,C,[l(`div`,w,[f[19]||=l(`span`,{class:`padi-badge-amber font-mono rounded-borders text-caption-10`},[l(`i`,{class:`fa-solid fa-bolt q-mr-xs`}),_(`JS `)],-1),l(`span`,T,` padi_functions/`+h(M.value)+`.js `,1),l(`button`,{type:`button`,class:`padi-btn-outline rounded-borders text-caption-10 font-mono`,style:{padding:`3px 8px`},title:`Copy endpoint path`,onClick:ut},[l(`span`,null,`/api/fn/`+h(M.value),1),f[18]||=l(`i`,{class:`fa-regular fa-copy text-emerald q-ml-xs`},null,-1)]),K.value?(v(),g(`span`,ke,`unsaved`)):a(``,!0)]),l(`div`,Ae,[l(`button`,{type:`button`,class:`padi-btn-outline rounded-borders text-caption-11`,onClick:f[1]||=e=>I.value=!I.value},[f[20]||=l(`i`,{class:`fa-solid fa-flask text-cyan text-caption-10`},null,-1),l(`span`,null,h(I.value?`Hide Test Runner`:`Test Runner`),1)]),l(`button`,{type:`button`,class:`padi-btn-emerald rounded-borders text-caption-11`,disabled:F.value,onClick:X},[f[21]||=l(`i`,{class:`fa-solid fa-floppy-disk text-caption-10`},null,-1),l(`span`,null,h(F.value?`Saving...`:`Save (Ctrl+S)`),1)],8,je),l(`button`,{type:`button`,class:`padi-btn-danger rounded-borders text-caption-11`,title:`Delete function`,onClick:ot},[...f[22]||=[l(`i`,{class:`fa-solid fa-trash`},null,-1)]])])]),l(`div`,Me,[l(`div`,Ne,[e(l(`textarea`,{"onUpdate:modelValue":f[2]||=e=>N.value=e,spellcheck:`false`,class:`col full-width padi-bg-code padi-border text-padi-main font-mono fn-code-editor rounded-borders q-pa-md`,onKeydown:[m(s(X,[`ctrl`,`prevent`]),[`s`]),m(s(lt,[`prevent`]),[`tab`])]},null,40,Pe),[[u,N.value]])]),I.value?(v(),g(`aside`,Fe,[l(`div`,Ie,[f[23]||=l(`div`,{class:`row items-center q-gutter-x-xs`},[l(`i`,{class:`fa-solid fa-flask text-cyan text-caption-11`}),l(`span`,{class:`text-caption text-weight-bold text-padi-main`},`Test Runner`)],-1),l(`button`,{type:`button`,class:`padi-btn-emerald rounded-borders text-caption-11`,disabled:L.value,onClick:ct},[l(`i`,{class:d([L.value?`fa-solid fa-circle-notch fa-spin`:`fa-solid fa-play`,`text-caption-10`])},null,2),l(`span`,null,h(L.value?`Running...`:`Run Test`),1)],8,Le)]),l(`div`,Re,[l(`div`,ze,[l(`div`,Be,[f[25]||=l(`label`,{class:`block text-caption-10 text-weight-bold text-padi-sec q-mb-xs`},`Method`,-1),e(l(`select`,{"onUpdate:modelValue":f[3]||=e=>B.value.method=e,class:`padi-select full-width font-mono rounded-borders`},[...f[24]||=[o(`<option value="GET" data-v-dd51ecfe>GET</option><option value="POST" data-v-dd51ecfe>POST</option><option value="PUT" data-v-dd51ecfe>PUT</option><option value="PATCH" data-v-dd51ecfe>PATCH</option><option value="DELETE" data-v-dd51ecfe>DELETE</option>`,5)]],512),[[ee,B.value.method]])]),l(`div`,Ve,[f[26]||=l(`label`,{class:`block text-caption-10 text-weight-bold text-padi-sec q-mb-xs`},`Endpoint`,-1),l(`input`,{value:`/api/fn/${M.value}`,readonly:``,class:`padi-input full-width font-mono rounded-borders text-padi-dim`},null,8,He)])]),l(`div`,null,[f[27]||=l(`label`,{class:`block text-caption-10 text-weight-bold text-padi-sec q-mb-xs`},` Query Params (JSON) `,-1),e(l(`textarea`,{"onUpdate:modelValue":f[4]||=e=>B.value.queryRaw=e,rows:`2`,placeholder:`{ "page": "1" }`,class:`padi-input full-width font-mono rounded-borders text-caption-11`},null,512),[[u,B.value.queryRaw]])]),l(`div`,null,[f[28]||=l(`label`,{class:`block text-caption-10 text-weight-bold text-padi-sec q-mb-xs`},` Request Body (JSON) `,-1),e(l(`textarea`,{"onUpdate:modelValue":f[5]||=e=>B.value.bodyRaw=e,rows:`5`,placeholder:`{ "items": [{ "product_id": 1, "qty": 2 }] }`,class:`padi-input full-width font-mono rounded-borders text-caption-11`},null,512),[[u,B.value.bodyRaw]])]),R.value?(v(),g(`div`,Ue,[l(`div`,We,[f[29]||=l(`span`,{class:`text-caption-10 text-weight-bold text-uppercase text-padi-sec`},`Response`,-1),l(`div`,Ge,[l(`span`,{class:d([`font-mono rounded-borders text-caption-10`,R.value.status<400?`padi-badge-emerald`:`padi-badge-rose`])},` HTTP `+h(R.value.status),3),l(`span`,Ke,h(R.value.duration_ms)+`ms`,1)])]),l(`pre`,qe,h(dt(R.value.body)),1),R.value.logs&&R.value.logs.length>0?(v(),g(`div`,Je,[f[30]||=l(`div`,{class:`text-caption-10 text-weight-bold text-uppercase text-amber q-mt-xs q-mb-xs`},` Console Logs (ctx.log) `,-1),l(`pre`,Ye,h(R.value.logs.join(`
`)),1)])):a(``,!0)])):a(``,!0),z.value?(v(),g(`div`,Xe,h(z.value),1)):a(``,!0)])])):a(``,!0)])],64)):(v(),g(`div`,Oe,[f[17]||=o(`<div class="empty-fn-box row items-center justify-center padi-bg-card padi-border rounded-borders" data-v-dd51ecfe><i class="fa-solid fa-bolt text-amber text-h5" data-v-dd51ecfe></i></div><div class="text-subtitle1 text-weight-bolder text-padi-main" data-v-dd51ecfe>Server-Side JS Functions (Hot-Reload)</div><div class="text-caption text-padi-muted" style="max-width:520px;" data-v-dd51ecfe> Write business logic, multi-table transactions (<code class="font-mono text-emerald" data-v-dd51ecfe>ctx.db.transaction</code>), dashboard aggregations, and webhook handlers in <code class="font-mono text-amber" data-v-dd51ecfe>padi_functions/*.js</code>. Edit via AI in your IDE or directly here — changes take effect immediately without recompiling the binary. </div>`,3),l(`div`,x,[l(`button`,{type:`button`,class:`padi-btn-emerald rounded-borders`,onClick:Z},[...f[15]||=[l(`i`,{class:`fa-solid fa-plus text-caption-10`},null,-1),l(`span`,null,`Create Function`,-1)]]),l(`button`,{type:`button`,class:`padi-btn-outline rounded-borders`,disabled:A.value,onClick:$},[f[16]||=l(`i`,{class:`fa-solid fa-wand-magic-sparkles text-cyan text-caption-10`},null,-1),l(`span`,null,h(A.value?`Syncing...`:`Sync padibase.d.ts`),1)],8,S)])]))]),n(re,{modelValue:V.value,"onUpdate:modelValue":f[7]||=e=>V.value=e,position:`right`,"full-height":``},{default:i(()=>[n(ie,{class:`padi-drawer-card column full-height no-wrap fn-new-drawer`},{default:i(()=>[l(`div`,Ze,[f[31]||=l(`div`,{class:`row items-center q-gutter-x-sm`},[l(`div`,{class:`fn-icon-box row items-center justify-center padi-badge-amber rounded-borders`},[l(`i`,{class:`fa-solid fa-bolt text-caption-11`})]),l(`div`,null,[l(`div`,{class:`text-subtitle2 text-weight-bold text-padi-main`},`New Server-Side Function`),l(`div`,{class:`text-caption text-padi-muted text-caption-10`},` Creates a hot-reloaded .js file in padi_functions/ `)])],-1),e(n(ne,{icon:`fa-solid fa-xmark`,flat:``,round:``,dense:``,color:`grey-5`},null,512),[[y]])]),n(ae,{class:`col scroll q-gutter-y-md q-pa-lg`},{default:i(()=>[l(`div`,null,[f[33]||=l(`label`,{class:`block text-caption text-weight-bold text-padi-sec q-mb-xs`},[_(` Function Name / Path `),l(`span`,{class:`text-rose`},`*`)],-1),e(l(`input`,{"onUpdate:modelValue":f[6]||=e=>U.value.name=e,placeholder:`e.g. checkout or reports/dashboard`,class:`padi-input full-width font-mono rounded-borders`,onKeyup:m(Q,[`enter`])},null,544),[[u,U.value.name]]),l(`div`,Qe,[f[32]||=_(` Exposed at `,-1),l(`code`,$e,`/api/fn/`+h(U.value.name||`name`),1)])]),l(`div`,null,[f[34]||=l(`label`,{class:`block text-caption text-weight-bold text-padi-sec q-mb-xs`},`Starter Template`,-1),l(`div`,et,[(v(),g(c,null,r(W,e=>l(`div`,{key:e.id,class:d([`q-pa-sm padi-bg-surface padi-border rounded-borders cursor-pointer`,{"padi-sub-item-active":U.value.template===e.id}]),onClick:t=>U.value.template=e.id},[l(`div`,tt,h(e.title),1),l(`div`,nt,h(e.desc),1)],10,E)),64))])])]),_:1}),l(`div`,rt,[e((v(),g(`button`,it,[...f[35]||=[_(`Cancel`,-1)]])),[[y]]),l(`button`,{type:`button`,class:`padi-btn-emerald rounded-borders`,disabled:H.value,onClick:Q},[f[36]||=l(`i`,{class:`fa-solid fa-plus text-caption-10`},null,-1),l(`span`,null,h(H.value?`Creating...`:`Create Function`),1)],8,at)])]),_:1})]),_:1},8,[`modelValue`])]))}},[[`__scopeId`,`data-v-dd51ecfe`]]);export{D as default};