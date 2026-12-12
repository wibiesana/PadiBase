const routes = [
  {
    path: '/',
    component: () => import('../layouts/MainLayout.vue'),
    children: [
      { path: '', redirect: '/tables' },
      { path: 'tables', component: () => import('../pages/table/IndexPage.vue') },
      { path: 'tables/:name', component: () => import('../pages/table/IndexPage.vue') },
      { path: 'collections', component: () => import('../pages/table/IndexPage.vue') },
      { path: 'collections/:name', component: () => import('../pages/table/IndexPage.vue') },
      { path: 'storage', component: () => import('../pages/storage/IndexPage.vue') },
      { path: 'storage/:bucket', component: () => import('../pages/storage/IndexPage.vue') },
      { path: 'endpoints', component: () => import('../pages/endpoints/IndexPage.vue') },
      { path: 'endpoints/fn/:fnName(.*)+', component: () => import('../pages/endpoints/IndexPage.vue') },
      { path: 'functions', redirect: { path: '/endpoints', query: { type: 'fn' } } },
      { path: 'sqlbuilder', component: () => import('../pages/queryBuilder/IndexPage.vue') },
      { path: 'realtime', component: () => import('../pages/realtime/IndexPage.vue') },
      { path: 'logs', component: () => import('../pages/realtime/IndexPage.vue') },
      { path: 'settings', component: () => import('../pages/settings/IndexPage.vue') },
      { path: 'settings/:tab', component: () => import('../pages/settings/IndexPage.vue') },
    ],
  },
  {
    path: '/login',
    component: () => import('../pages/auth/IndexPage.vue'),
  },
  {
    path: '/:catchAll(.*)*',
    component: () => import('../pages/notFound/IndexPage.vue'),
  },
]

export default routes
