import { createRouter, createWebHistory } from 'vue-router'
import HomeView from '../views/HomeView.vue'
import LoginView from '../views/LoginView.vue'
import RegisterView from '../views/RegisterView.vue'
import DashboardView from '../views/DashboardView.vue'
import ClassDetailView from '../views/ClassDetailView.vue'
import JoinClassView from '../views/JoinClassView.vue'
import QuizPlayerView from '../views/QuizPlayerView.vue'
import AdminDashboardView from '../views/AdminDashboardView.vue'

export const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', name: 'home', component: HomeView },
    { path: '/login', name: 'login', component: LoginView },
    { path: '/register', name: 'register', component: RegisterView },
    { path: '/teacher/dashboard', name: 'teacher-dashboard', component: DashboardView },
    { path: '/teacher/classes/:publicId', name: 'teacher-class-detail', component: ClassDetailView },
    { path: '/student/dashboard', name: 'student-dashboard', component: DashboardView },
    { path: '/student/join-class', name: 'student-join-class', component: JoinClassView },
    { path: '/student/classes/:publicId', name: 'student-class-detail', component: ClassDetailView },
    { path: '/student/quiz/:publicId', name: 'student-quiz', component: QuizPlayerView },
    { path: '/admin/dashboard', name: 'admin-dashboard', component: AdminDashboardView }
  ]
})
