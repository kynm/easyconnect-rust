import { createMemoryHistory, createRouter, createWebHistory } from 'vue-router'
import HomeView from '../views/HomeView.vue'
import LoginView from '../views/LoginView.vue'
import RegisterView from '../views/RegisterView.vue'
import DashboardView from '../views/DashboardView.vue'
import ClassDetailView from '../views/ClassDetailView.vue'
import JoinClassView from '../views/JoinClassView.vue'
import StudentAssignmentsView from '../views/StudentAssignmentsView.vue'
import QuizPlayerView from '../views/QuizPlayerView.vue'
import AdminDashboardView from '../views/AdminDashboardView.vue'
import PricingView from '../views/PricingView.vue'

export const router = createRouter({
  history: typeof window !== 'undefined' ? createWebHistory() : createMemoryHistory(),
  routes: [
    { path: '/', name: 'home', component: HomeView },
    { path: '/pricing', name: 'pricing', component: PricingView },
    { path: '/login', name: 'login', component: LoginView },
    { path: '/register', name: 'register', component: RegisterView },
    { path: '/teacher/dashboard', name: 'teacher-dashboard', component: DashboardView },
    { path: '/teacher/classes/:publicId', name: 'teacher-class-detail', component: ClassDetailView },
    { path: '/student/dashboard', name: 'student-dashboard', component: DashboardView },
    { path: '/student/join-class', name: 'student-join-class', component: JoinClassView },
    { path: '/student/assignments', name: 'student-assignments', component: StudentAssignmentsView },
    { path: '/student/classes/:publicId', name: 'student-class-detail', component: ClassDetailView },
    { path: '/student/quiz/:publicId', name: 'student-quiz', component: QuizPlayerView },
    { path: '/admin/dashboard', name: 'admin-dashboard', component: AdminDashboardView }
  ]
})
