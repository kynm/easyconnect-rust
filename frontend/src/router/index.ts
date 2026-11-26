import { createMemoryHistory, createRouter, createWebHistory } from 'vue-router'
import HomeView from '../views/HomeView.vue'
import PricingView from '../views/PricingView.vue'
import PublicTopicView from '../views/PublicTopicView.vue'
import FaqView from '../views/FaqView.vue'
import LegalView from '../views/LegalView.vue'
import GuideHubView from '../views/GuideHubView.vue'
import GuideArticleView from '../views/GuideArticleView.vue'
import ClassInvitationView from '../views/ClassInvitationView.vue'
import LoginView from '../views/LoginView.vue'
import RegisterView from '../views/RegisterView.vue'
import DashboardView from '../views/DashboardView.vue'
import ClassDetailView from '../views/ClassDetailView.vue'
import JoinClassView from '../views/JoinClassView.vue'
import StudentAssignmentsView from '../views/StudentAssignmentsView.vue'
import QuizPlayerView from '../views/QuizPlayerView.vue'
import AdminDashboardView from '../views/AdminDashboardView.vue'

export const router = createRouter({
  history: typeof window !== 'undefined' ? createWebHistory() : createMemoryHistory(),
  routes: [
    // Public SEO & Static Pages (100% standalone EasyConnect)
    { path: '/', name: 'home', component: HomeView },
    { path: '/gioi-thieu', name: 'about', component: PublicTopicView },
    { path: '/tinh-nang', name: 'features', component: PublicTopicView },
    { path: '/hoc-sinh', name: 'students', component: PublicTopicView },
    { path: '/trung-tam-giao-duc', name: 'centers', component: PublicTopicView },
    { path: '/ket-qua-hoc-tap', name: 'learning-results', component: PublicTopicView },
    { path: '/huong-dan-cai-dat', name: 'install-guide', component: PublicTopicView },
    { path: '/bao-mat', name: 'security', component: PublicTopicView },
    { path: '/support', name: 'support', component: PublicTopicView },
    { path: '/huong-dan', name: 'guide', component: GuideHubView },
    { path: '/huong-dan/:role', name: 'guide-role', component: GuideHubView },
    { path: '/huong-dan/:role/:slug', name: 'guide-article', component: GuideArticleView },
    { path: '/faq', name: 'faq', component: FaqView },
    { path: '/pricing', name: 'pricing', component: PricingView },
    { path: '/privacy-policy', name: 'privacy-policy', component: LegalView },
    { path: '/terms-of-service', name: 'terms-of-service', component: LegalView },
    { path: '/data-deletion', name: 'data-deletion', component: LegalView },
    { path: '/j/:token', name: 'class-invitation', component: ClassInvitationView },

    // Auth
    { path: '/login', name: 'login', component: LoginView },
    { path: '/register', name: 'register', component: RegisterView },

    // Teacher & Student & Admin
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
