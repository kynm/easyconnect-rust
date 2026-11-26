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
import OnboardingView from '../views/OnboardingView.vue'
import AccountSecurityView from '../views/AccountSecurityView.vue'
import RecoverAccountView from '../views/RecoverAccountView.vue'
import DashboardView from '../views/DashboardView.vue'
import ClassDetailView from '../views/ClassDetailView.vue'
import JoinClassView from '../views/JoinClassView.vue'
import StudentAssignmentsView from '../views/StudentAssignmentsView.vue'
import StudentAccountView from '../views/StudentAccountView.vue'
import StudentAttemptReviewView from '../views/StudentAttemptReviewView.vue'
import QuizPlayerView from '../views/QuizPlayerView.vue'
import TeacherClassesView from '../views/TeacherClassesView.vue'
import TeacherContentView from '../views/TeacherContentView.vue'
import TeacherAssignmentsView from '../views/TeacherAssignmentsView.vue'
import TeacherQuestionsView from '../views/TeacherQuestionsView.vue'
import TeacherExamImportView from '../views/TeacherExamImportView.vue'
import TeacherQuizzesView from '../views/TeacherQuizzesView.vue'
import TeacherQuizAnalyticsView from '../views/TeacherQuizAnalyticsView.vue'
import TeacherDriveView from '../views/TeacherDriveView.vue'
import TeacherSubscriptionView from '../views/TeacherSubscriptionView.vue'
import TeacherSettingsView from '../views/TeacherSettingsView.vue'
import AdminLoginView from '../views/AdminLoginView.vue'
import AdminDashboardView from '../views/AdminDashboardView.vue'
import AdminPortalView from '../views/AdminPortalView.vue'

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

    // Auth & Account Security
    { path: '/login', name: 'login', component: LoginView },
    { path: '/register', name: 'register', component: RegisterView },
    { path: '/onboarding', name: 'onboarding', component: OnboardingView },
    { path: '/account/security', name: 'account-security', component: AccountSecurityView },
    { path: '/recover-account', name: 'recover-account', component: RecoverAccountView },

    // Teacher Portal
    { path: '/teacher/dashboard', name: 'teacher-dashboard', component: DashboardView },
    { path: '/teacher/classes', name: 'teacher-classes', component: TeacherClassesView },
    { path: '/teacher/classes/:publicId', name: 'teacher-class-detail', component: ClassDetailView },
    { path: '/teacher/content', name: 'teacher-content', component: TeacherContentView },
    { path: '/teacher/assignments', name: 'teacher-assignments', component: TeacherAssignmentsView },
    { path: '/teacher/questions', name: 'teacher-questions', component: TeacherQuestionsView },
    { path: '/teacher/exam-import', name: 'teacher-exam-import', component: TeacherExamImportView },
    { path: '/teacher/quizzes', name: 'teacher-quizzes', component: TeacherQuizzesView },
    { path: '/teacher/quizzes/:publicId/analytics', name: 'teacher-quiz-analytics', component: TeacherQuizAnalyticsView },
    { path: '/teacher/connect-google-drive', name: 'teacher-drive', component: TeacherDriveView },
    { path: '/teacher/subscription', name: 'teacher-subscription', component: TeacherSubscriptionView },
    { path: '/teacher/settings', name: 'teacher-settings', component: TeacherSettingsView },

    // Student Portal
    { path: '/student/dashboard', name: 'student-dashboard', component: DashboardView },
    { path: '/student/join-class', name: 'student-join-class', component: JoinClassView },
    { path: '/student/assignments', name: 'student-assignments', component: StudentAssignmentsView },
    { path: '/student/account', name: 'student-account', component: StudentAccountView },
    { path: '/student/attempts/:publicId/review', name: 'student-attempt-review', component: StudentAttemptReviewView },
    { path: '/student/classes/:publicId', name: 'student-class-detail', component: ClassDetailView },
    { path: '/student/quiz/:publicId', name: 'student-quiz', component: QuizPlayerView },

    // Admin Portal
    { path: '/admin/login', name: 'admin-login', component: AdminLoginView },
    { path: '/admin/dashboard', name: 'admin-dashboard', component: AdminDashboardView },
    { path: '/admin/teachers', name: 'admin-teachers', component: AdminPortalView },
    { path: '/admin/tenants', name: 'admin-tenants', component: AdminPortalView },
    { path: '/admin/plans', name: 'admin-plans', component: AdminPortalView },
    { path: '/admin/subscriptions', name: 'admin-subscriptions', component: AdminPortalView },
    { path: '/admin/orders', name: 'admin-orders', component: AdminPortalView },
    { path: '/admin/payments', name: 'admin-payments', component: AdminPortalView },
    { path: '/admin/revenue', name: 'admin-revenue', component: AdminPortalView },
    { path: '/admin/analytics', name: 'admin-analytics', component: AdminPortalView },
    { path: '/admin/notifications', name: 'admin-notifications', component: AdminPortalView },
    { path: '/admin/audit-logs', name: 'admin-audit-logs', component: AdminPortalView },
    { path: '/admin/administrators', name: 'admin-administrators', component: AdminPortalView },
    { path: '/admin/system/deployment', name: 'admin-deployment', component: AdminPortalView }
  ]
})
