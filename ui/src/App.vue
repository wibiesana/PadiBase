<template>
  <router-view v-slot="{ Component }">
    <Transition name="padi-fade" mode="out-in">
      <component :is="Component" />
    </Transition>
  </router-view>
</template>
