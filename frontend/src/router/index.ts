import { createRouter, createWebHistory } from 'vue-router'
import HomeView from '../views/HomeView.vue'
import LoginView from '../views/LoginView.vue'
import RegisterView from '../views/RegisterView.vue'
import DashboardView from '../views/DashboardView.vue'
import QuizPlayerView from '../views/QuizPlayerView.vue'

export const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', name: 'home', component: HomeView },
    { path: '/login', name: 'login', component: LoginView },
    { path: '/register', name: 'register', component: RegisterView },
    { path: '/teacher/dashboard', name: 'teacher-dashboard', component: DashboardView },
    { path: '/student/dashboard', name: 'student-dashboard', component: DashboardView },
    { path: '/student/quiz/:publicId', name: 'student-quiz', component: QuizPlayerView }
  ]
})
