<template>
  <router-view v-slot="{ Component, route }">
    <component :is="Component"
      :key="route.name === 'teacher-class-detail' || route.name === 'student-class-detail' ? route.path : undefined" />
  </router-view>
</template>
