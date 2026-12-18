<template>
  <div class="fullscreen padi-bg-base has-text-centered p-4 flex is-flex is-align-items-center is-justify-content-center">
    <div>
      <div class="not-found-code text-primary">404</div>
      <div class="is-size-2 not-found-subtitle mb-4">Oops. Nothing here...</div>
      <b-button type="is-primary" tag="router-link" to="/" size="is-medium">
        Go Home
      </b-button>
    </div>
  </div>
</template>

<style scoped>
.not-found-code {
  font-size: 24vh;
  font-weight: 800;
  line-height: 1;
}
.not-found-subtitle {
  opacity: 0.6;
}
</style>
