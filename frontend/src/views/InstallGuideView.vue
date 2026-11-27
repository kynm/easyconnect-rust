<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import HomeFooter from '../components/HomeFooter.vue'
import { detectDevice, detectDeviceSync, hasInstallPrompt, promptPwaInstall, type InstallGuide } from '../services/install-device'

const detected = ref(detectDeviceSync())
const activeGuide = ref(detected.value.recommendedGuide)
const showManualSelector = ref(false)
const canPromptInstall = ref(hasInstallPrompt())
const installState = ref<'idle' | 'installing' | 'accepted' | 'dismissed'>('idle')
const copySuccess = ref(false)
const copyError = ref(false)
const posterDialog = ref<HTMLDialogElement>()
const installOrigin = window.location.origin
const installHost = window.location.host
const questions = [
  {
    q: "EasyConnect có cần tải từ CH Play (Google Play) hay App Store không?",
    a: "Không. EasyConnect là ứng dụng Web App (Progressive Web App) hiện đại. Bạn chỉ cần thêm lối tắt ra màn hình chính điện thoại trực tiếp từ trình duyệt mà không cần tải từ CH Play hay App Store."
  },
  {
    q: "Cài đặt EasyConnect lên màn hình chính có tốn dung lượng bộ nhớ máy không?",
    a: "EasyConnect có thể cài trực tiếp từ trình duyệt. Dung lượng bộ nhớ dành cho lối tắt và dữ liệu bộ nhớ đệm tùy thuộc vào thiết bị và trình duyệt."
  },
  {
    q: "Tôi có cần cập nhật ứng dụng thủ công khi có tính năng mới không?",
    a: "EasyConnect cập nhật qua trình duyệt. Khi có bản cập nhật mới, bạn có thể tải lại hoặc mở lại ứng dụng để sử dụng phiên bản mới."
  },
  {
    q: "Tại sao trên iPhone tôi không thấy nút \"Thêm vào màn hình chính\"?",
    a: "Trên iPhone/iPad, Apple chỉ hỗ trợ tính năng thêm vào màn hình chính tốt nhất qua trình duyệt Safari. Nếu bạn đang mở link từ Zalo, Facebook hoặc Chrome, hãy nhấn nút chia sẻ để chọn \"Mở bằng Safari\", sau đó chọn biểu tượng Chia sẻ > \"Thêm vào Màn hình chính\"."
  },
  {
    q: "Học sinh và giáo viên sử dụng cùng một ứng dụng hay khác nhau?",
    a: "Học sinh và giáo viên đều sử dụng chung một ứng dụng EasyConnect duy nhất. Hệ thống sẽ tự động chuyển đổi giao diện phù hợp dựa trên tài khoản đăng nhập của bạn."
  }
]

let guideSelected = false
let copyTimer: number | undefined

function selectGuide(guide: InstallGuide) {
  activeGuide.value = guide
  guideSelected = true
}

function showInstallPrompt() {
  canPromptInstall.value = true
  installState.value = 'idle'
}

function finishInstallation() {
  canPromptInstall.value = false
  installState.value = 'accepted'
}

async function triggerInstallPrompt() {
  installState.value = 'installing'
  try {
    const outcome = await promptPwaInstall()
    installState.value = outcome === 'accepted' ? 'accepted' : 'dismissed'
  } catch {
    installState.value = 'dismissed'
  } finally {
    canPromptInstall.value = hasInstallPrompt()
  }
}

async function copyUrl() {
  window.clearTimeout(copyTimer)
  copySuccess.value = false
  copyError.value = false
  try {
    await navigator.clipboard.writeText(installOrigin)
    copySuccess.value = true
    copyTimer = window.setTimeout(() => { copySuccess.value = false }, 3000)
  } catch {
    copyError.value = true
  }
}

function openPoster() {
  posterDialog.value?.showModal()
}

onMounted(async () => {
  window.addEventListener('easyconnect:can-install', showInstallPrompt)
  window.addEventListener('appinstalled', finishInstallation)
  detected.value = await detectDevice()
  if (!guideSelected) activeGuide.value = detected.value.recommendedGuide
})

onUnmounted(() => {
  window.removeEventListener('easyconnect:can-install', showInstallPrompt)
  window.removeEventListener('appinstalled', finishInstallation)
  window.clearTimeout(copyTimer)
})
</script>

<template>
  <div class="ec-public-copy text-slate-700">
    <!-- Top Breadcrumb -->
    <div class="bg-white border-b border-slate-200 py-2.5 sm:py-3">
        <div class="max-w-6xl mx-auto px-3 sm:px-6 lg:px-8 flex items-center justify-between text-xs text-slate-500 gap-2">
            <nav aria-label="Breadcrumb" class="flex items-center space-x-1.5 sm:space-x-2 min-w-0 flex-1 overflow-hidden">
                <RouterLink to="/" class="hover:text-blue-600 transition-colors whitespace-nowrap shrink-0">Trang chủ</RouterLink>
                <span class="text-slate-300 shrink-0">&rsaquo;</span>
                <RouterLink to="/huong-dan" class="hover:text-blue-600 transition-colors whitespace-nowrap shrink-0 hidden sm:inline">Hướng dẫn</RouterLink>
                <span class="text-slate-300 shrink-0 hidden sm:inline">&rsaquo;</span>
                <span class="text-slate-800 font-semibold truncate whitespace-nowrap min-w-0">Cài đặt Web App</span>
            </nav>
            <RouterLink to="/" class="text-blue-600 font-bold hover:underline flex items-center shrink-0 whitespace-nowrap text-xs ml-auto">
                <span>&larr; <span class="hidden sm:inline">Về </span>trang chủ</span>
            </RouterLink>
        </div>
    </div>

    <!-- Main Container with Alpine.js Reactive State -->
    <main class="flex-1 shrink-0 w-full bg-slate-50 pb-16"
        id="install-content"
    >

        <section class="bg-gradient-to-b from-blue-50/70 via-white to-slate-50 border-b border-slate-200/80 pt-8 sm:pt-16 pb-10 sm:pb-20">
            <div class="max-w-5xl mx-auto px-3 sm:px-6 lg:px-8 text-center space-y-4 sm:space-y-6">

                <div class="inline-flex items-center justify-center p-2.5 sm:p-4 bg-white rounded-3xl shadow-lg shadow-blue-500/10 border border-slate-100 ec-brand-glow mb-1 sm:mb-2">
                    <img src="/images/logo-ui.webp" alt="EasyConnect Logo" class="h-12 sm:h-20 w-auto object-contain" width="80" height="80">
                </div>

                <div class="flex flex-wrap items-center justify-center gap-1.5 sm:gap-2">
                    <span class="inline-flex items-center gap-1 sm:gap-1.5 px-2.5 sm:px-3 py-1 rounded-full text-[11px] sm:text-xs font-bold bg-blue-100/80 text-blue-800 border border-blue-200">
                        <svg class="w-3.5 h-3.5 text-blue-600 shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd"/></svg>
                        <span>Web App hiện đại</span>
                    </span>
                    <span class="inline-flex items-center gap-1 sm:gap-1.5 px-2.5 sm:px-3 py-1 rounded-full text-[11px] sm:text-xs font-bold bg-emerald-100/80 text-emerald-800 border border-emerald-200">
                        <svg class="w-3.5 h-3.5 text-emerald-600 shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm1-11a1 1 0 10-2 0v2H7a1 1 0 100 2h2v2a1 1 0 102 0v-2h2a1 1 0 100-2h-2V7z" clip-rule="evenodd"/></svg>
                        <span>Không cần CH Play hay App Store</span>
                    </span>
                    <span class="inline-flex items-center gap-1 sm:gap-1.5 px-2.5 sm:px-3 py-1 rounded-full text-[11px] sm:text-xs font-semibold bg-amber-100/80 text-amber-800 border border-amber-200">
                        <span>⚡ Truy cập 1 chạm • Siêu nhẹ máy (&lt; 1MB)</span>
                    </span>
                </div>

                <div class="space-y-2 sm:space-y-3">
                    <h1 class="text-xl sm:text-3xl md:text-5xl font-black text-slate-900 tracking-tight leading-tight uppercase break-words">
                        CÀI ĐẶT EASYCONNECT LÊN ĐIỆN THOẠI
                    </h1>
                    <p class="max-w-3xl mx-auto text-xs sm:text-base md:text-lg text-slate-600 leading-relaxed px-1">
                        Đưa EasyConnect ra màn hình chính để truy cập nhanh chóng, thuận tiện mà không cần tải ứng dụng từ kho ứng dụng.
                    </p>
                </div>

                <div class="flex flex-col sm:flex-row items-center justify-center gap-2.5 sm:gap-3 pt-2">
                    <a href="#instructions" class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-5 sm:px-6 py-3 sm:py-3.5 rounded-xl sm:rounded-2xl text-xs sm:text-base font-bold text-white bg-blue-600 hover:bg-blue-700 shadow-lg shadow-blue-500/25 transition-all transform hover:-translate-y-0.5 min-h-[44px]">
                        <span>Xem hướng dẫn cài đặt</span>
                        <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M19 9l-7 7-7-7"/></svg>
                    </a>

                    <a href="/app" class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-5 sm:px-6 py-3 sm:py-3.5 rounded-xl sm:rounded-2xl text-xs sm:text-base font-bold text-slate-800 bg-white hover:bg-slate-50 border border-slate-200 shadow-sm transition-all min-h-[44px]">
                        <span>Mở EasyConnect</span>
                        <svg class="w-4 h-4 text-slate-500" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14"/></svg>
                    </a>

                    <button
                        v-show="canPromptInstall && installState === 'idle'"

                        @click="triggerInstallPrompt()"
                        type="button"
                        class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-5 sm:px-6 py-3 sm:py-3.5 rounded-xl sm:rounded-2xl text-xs sm:text-base font-bold text-emerald-950 bg-emerald-400 hover:bg-emerald-300 shadow-lg shadow-emerald-500/20 transition-all min-h-[44px] animate-pulse"
                    >
                        <svg class="w-5 h-5 text-emerald-950" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4"/></svg>
                        <span>Cài đặt EasyConnect ngay</span>
                    </button>
                </div>

                <div v-show="installState === 'accepted'" class="p-3.5 sm:p-4 rounded-xl sm:rounded-2xl bg-emerald-50 border border-emerald-200 text-emerald-800 text-xs sm:text-sm max-w-md mx-auto flex items-center justify-center gap-2">
                    <svg class="w-4 h-4 sm:w-5 sm:h-5 text-emerald-600 shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd"/></svg>
                    <span>Ứng dụng EasyConnect đã được thêm vào màn hình chính của bạn!</span>
                </div>

            </div>
        </section>

        <div class="max-w-5xl mx-auto px-3 sm:px-6 lg:px-8 pt-6 sm:pt-12 space-y-6 sm:space-y-10">

            <section
                v-show="detected.isStandalone"

                class="rounded-2xl sm:rounded-3xl bg-gradient-to-r from-emerald-500 to-teal-600 p-4 sm:p-6 md:p-8 text-white shadow-xl shadow-emerald-500/15 relative overflow-hidden"
            >
                <div class="flex flex-col md:flex-row items-start md:items-center justify-between gap-4 sm:gap-6 relative z-10">
                    <div class="space-y-1.5 sm:space-y-2">
                        <div class="inline-flex items-center gap-1.5 sm:gap-2 px-2.5 sm:px-3 py-0.5 sm:py-1 rounded-full bg-white/20 backdrop-blur-xs text-[11px] sm:text-xs font-bold text-white uppercase tracking-wider">
                            <span class="w-2 h-2 rounded-full bg-emerald-200 animate-ping"></span>
                            CHẾ ĐỘ ỨNG DỤNG (WEB APP)
                        </div>
                        <h2 class="text-lg sm:text-2xl font-black">
                            Bạn đang sử dụng EasyConnect ở chế độ ứng dụng
                        </h2>
                        <p class="text-emerald-50 text-xs sm:text-sm md:text-base max-w-xl leading-relaxed">
                            EasyConnect đã được thêm vào màn hình chính và đang hoạt động độc lập trên thiết bị của bạn. Chúc bạn có trải nghiệm tuyệt vời!
                        </p>
                    </div>
                    <div class="flex flex-col sm:flex-row gap-2.5 sm:gap-3 w-full md:w-auto">
                        <a href="/app" class="inline-flex items-center justify-center px-4 sm:px-5 py-2.5 sm:py-3 rounded-xl font-bold bg-white text-emerald-800 hover:bg-emerald-50 transition shadow-sm text-xs sm:text-sm min-h-[44px]">
                            Tiếp tục sử dụng EasyConnect
                        </a>
                        <button type="button" @click="detected.isStandalone = false" class="inline-flex items-center justify-center px-4 py-2.5 sm:py-3 rounded-xl font-semibold bg-emerald-700/60 hover:bg-emerald-700 text-white text-xs min-h-[44px] transition">
                            Xem lại hướng dẫn cài đặt
                        </button>
                    </div>
                </div>
            </section>

            <section id="instructions" class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 md:p-8 space-y-4 sm:space-y-6">

                <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 sm:gap-4 border-b border-slate-100 pb-4 sm:pb-6">
                    <div>
                        <div class="inline-flex items-center gap-1.5 sm:gap-2 text-[11px] sm:text-xs font-bold uppercase tracking-wider text-blue-600 mb-1">
                            <span class="w-2 h-2 rounded-full bg-blue-600"></span>
                            NHẬN DIỆN THIẾT BỊ TỰ ĐỘNG
                        </div>
                        <h2 class="text-lg sm:text-2xl font-black text-slate-900 leading-tight">
                            Hướng dẫn dành cho thiết bị của bạn
                        </h2>
                    </div>

                    <button
                        type="button"
                        aria-controls="install-device-selector" :aria-expanded="showManualSelector" @click="showManualSelector = !showManualSelector"
                        class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-3.5 sm:px-4 py-2.5 rounded-xl text-xs sm:text-sm font-bold text-slate-700 bg-slate-100 hover:bg-slate-200 transition-colors shrink-0 min-h-[44px]"
                    >
                        <svg class="w-4 h-4 text-slate-500" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 9l4-4 4 4m0 6l-4 4-4-4"/></svg>
                        <span>{{ showManualSelector ? 'Ẩn bộ chọn thiết bị' : 'Chọn thiết bị khác' }}</span>
                    </button>
                </div>

                <div class="bg-gradient-to-r from-blue-50 to-indigo-50/60 rounded-xl sm:rounded-2xl p-3.5 sm:p-6 border border-blue-100 flex flex-col sm:flex-row sm:items-center justify-between gap-3 sm:gap-4">
                    <div class="space-y-1.5">
                        <div class="flex flex-wrap items-center gap-1.5 sm:gap-2">
                            <span class="text-[11px] sm:text-xs font-semibold text-slate-500">Thiết bị nhận diện:</span>
                            <span class="inline-flex items-center gap-1.5 px-2.5 sm:px-3 py-1 rounded-lg text-xs font-black bg-white text-blue-700 border border-blue-200 shadow-xs break-all sm:break-normal">{{ detected.displayName }}</span>
                            <span class="inline-flex items-center px-2 py-0.5 rounded-md text-[10px] sm:text-[11px] font-medium bg-blue-100/70 text-blue-800">{{ detected.isStandalone ? 'Đang mở dưới dạng Web App' : 'Trình duyệt web' }}</span>
                        </div>
                        <p class="text-xs sm:text-sm text-slate-700 font-medium leading-relaxed">{{ detected.summaryMessage }}</p>
                    </div>

                    <div class="self-start sm:self-auto shrink-0 flex items-center gap-2">
                        <span class="inline-flex items-center px-2.5 sm:px-3 py-1 sm:py-1.5 rounded-lg sm:rounded-xl text-[11px] sm:text-xs font-bold bg-blue-600 text-white shadow-xs">
                            ✓ Đã chọn tự động
                        </span>
                    </div>
                </div>

                <div v-show="showManualSelector" id="install-device-selector" class="space-y-3 pt-2">
                    <p class="text-xs font-bold text-slate-600 uppercase tracking-wider">
                        Danh sách cấu hình thiết bị:
                    </p>
                    <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-1.5 sm:gap-2">

                        <button
                            type="button"
                            @click="selectGuide('android-chrome')"
                            data-guide-choice="android-chrome" :aria-pressed="activeGuide === 'android-chrome'" :class="activeGuide === 'android-chrome' ? 'bg-blue-600 text-white shadow-md shadow-blue-500/20 border-blue-600' : 'bg-white text-slate-700 hover:bg-slate-50 border-slate-200'"
                            class="p-2 sm:p-3 rounded-xl sm:rounded-2xl border text-center transition-all min-h-[44px] flex flex-col items-center justify-center gap-0.5 sm:gap-1"
                        >
                            <span class="text-[11px] sm:text-xs font-bold leading-tight">Android</span>
                            <span class="text-[10px] sm:text-[11px] opacity-80 leading-tight">Chrome</span>
                        </button>

                        <button
                            type="button"
                            @click="selectGuide('android-samsung')"
                            data-guide-choice="android-samsung" :aria-pressed="activeGuide === 'android-samsung'" :class="activeGuide === 'android-samsung' ? 'bg-blue-600 text-white shadow-md shadow-blue-500/20 border-blue-600' : 'bg-white text-slate-700 hover:bg-slate-50 border-slate-200'"
                            class="p-2 sm:p-3 rounded-xl sm:rounded-2xl border text-center transition-all min-h-[44px] flex flex-col items-center justify-center gap-0.5 sm:gap-1"
                        >
                            <span class="text-[11px] sm:text-xs font-bold leading-tight">Android</span>
                            <span class="text-[10px] sm:text-[11px] opacity-80 leading-tight break-words">Samsung Internet</span>
                        </button>

                        <button
                            type="button"
                            @click="selectGuide('android-other')"
                            data-guide-choice="android-other" :aria-pressed="activeGuide === 'android-other'" :class="activeGuide === 'android-other' ? 'bg-blue-600 text-white shadow-md shadow-blue-500/20 border-blue-600' : 'bg-white text-slate-700 hover:bg-slate-50 border-slate-200'"
                            class="p-2 sm:p-3 rounded-xl sm:rounded-2xl border text-center transition-all min-h-[44px] flex flex-col items-center justify-center gap-0.5 sm:gap-1"
                        >
                            <span class="text-[11px] sm:text-xs font-bold leading-tight">Android</span>
                            <span class="text-[10px] sm:text-[11px] opacity-80 leading-tight">Trình duyệt khác</span>
                        </button>

                        <button
                            type="button"
                            @click="selectGuide('ios-safari')"
                            data-guide-choice="ios-safari" :aria-pressed="activeGuide === 'ios-safari'" :class="activeGuide === 'ios-safari' ? 'bg-blue-600 text-white shadow-md shadow-blue-500/20 border-blue-600' : 'bg-white text-slate-700 hover:bg-slate-50 border-slate-200'"
                            class="p-2 sm:p-3 rounded-xl sm:rounded-2xl border text-center transition-all min-h-[44px] flex flex-col items-center justify-center gap-0.5 sm:gap-1"
                        >
                            <span class="text-[11px] sm:text-xs font-bold leading-tight">iPhone / iPad</span>
                            <span class="text-[10px] sm:text-[11px] opacity-80 leading-tight">Safari</span>
                        </button>

                        <button
                            type="button"
                            @click="selectGuide('ios-other')"
                            data-guide-choice="ios-other" :aria-pressed="activeGuide === 'ios-other'" :class="activeGuide === 'ios-other' ? 'bg-blue-600 text-white shadow-md shadow-blue-500/20 border-blue-600' : 'bg-white text-slate-700 hover:bg-slate-50 border-slate-200'"
                            class="p-2 sm:p-3 rounded-xl sm:rounded-2xl border text-center transition-all min-h-[44px] flex flex-col items-center justify-center gap-0.5 sm:gap-1"
                        >
                            <span class="text-[11px] sm:text-xs font-bold leading-tight">iPhone / iPad</span>
                            <span class="text-[10px] sm:text-[11px] opacity-80 leading-tight">Chrome / Khác</span>
                        </button>

                        <button
                            type="button"
                            @click="selectGuide('desktop')"
                            data-guide-choice="desktop" :aria-pressed="activeGuide === 'desktop'" :class="activeGuide === 'desktop' ? 'bg-blue-600 text-white shadow-md shadow-blue-500/20 border-blue-600' : 'bg-white text-slate-700 hover:bg-slate-50 border-slate-200'"
                            class="p-2 sm:p-3 rounded-xl sm:rounded-2xl border text-center transition-all min-h-[44px] flex flex-col items-center justify-center gap-0.5 sm:gap-1"
                        >
                            <span class="text-[11px] sm:text-xs font-bold leading-tight">Máy tính</span>
                            <span class="text-[10px] sm:text-[11px] opacity-80 leading-tight">Chrome / Edge</span>
                        </button>
                    </div>
                </div>

            </section>

            <section v-if="activeGuide === 'android-chrome'" data-install-guide="android-chrome" class="space-y-4 sm:space-y-6">
                <div class="flex items-center gap-2.5 sm:gap-3">
                    <span class="flex items-center justify-center w-9 h-9 sm:w-10 sm:h-10 rounded-xl sm:rounded-2xl bg-emerald-100 text-emerald-800 font-black shrink-0 text-sm sm:text-base">
                        🤖
                    </span>
                    <div>
                        <h3 class="text-lg sm:text-2xl font-black text-slate-900 leading-tight">
                            Hướng dẫn cho Android – Google Chrome
                        </h3>
                        <p class="text-xs sm:text-sm text-slate-500">
                            Dành cho Samsung, Xiaomi, OPPO, vivo, Realme, Google Pixel... đang mở bằng trình duyệt Chrome.
                        </p>
                    </div>
                </div>

                <div v-show="canPromptInstall && installState === 'idle'" class="p-4 sm:p-5 rounded-2xl sm:rounded-3xl bg-emerald-50 border-2 border-emerald-300 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-3 sm:gap-4">
                    <div class="flex items-center gap-3">
                        <div class="w-9 h-9 sm:w-10 sm:h-10 rounded-xl sm:rounded-2xl bg-emerald-500 text-white flex items-center justify-center shrink-0 font-bold text-sm sm:text-base">
                            ↓
                        </div>
                        <div>
                            <h4 class="text-xs sm:text-base font-bold text-emerald-900">Trình duyệt của bạn hỗ trợ Cài đặt trực tiếp!</h4>
                            <p class="text-[11px] sm:text-xs text-emerald-700">Chỉ cần nhấn nút bên dưới để trình duyệt tự động thêm EasyConnect ra màn hình chính.</p>
                        </div>
                    </div>
                    <button
                        type="button"
                        @click="triggerInstallPrompt()"
                        class="w-full sm:w-auto px-4 sm:px-5 py-2.5 sm:py-3 rounded-xl font-bold bg-emerald-600 hover:bg-emerald-700 text-white shadow-md text-xs sm:text-sm transition min-h-[44px] shrink-0"
                    >
                        Cài đặt EasyConnect ngay
                    </button>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-2 gap-4 sm:gap-6">

                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 flex flex-col justify-between space-y-3 sm:space-y-4">
                        <div class="space-y-1.5 sm:space-y-2">
                            <div class="flex items-center gap-2.5 sm:gap-3">
                                <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-emerald-600 text-white flex items-center justify-center font-black text-xs sm:text-sm ec-step-badge shrink-0">1</span>
                                <h4 class="text-sm sm:text-base font-bold text-slate-900">Mở trình duyệt Chrome</h4>
                            </div>
                            <p class="text-xs sm:text-sm text-slate-600">
                                Trên điện thoại, tìm và nhấn mở ứng dụng <strong>Google Chrome</strong>.
                            </p>
                        </div>
                        <div class="rounded-xl sm:rounded-2xl overflow-hidden border border-slate-100 bg-slate-50 p-2 flex justify-center">
                            <img src="/images/guide-install/android-step-1.png" alt="Bước 1: Mở Chrome trên Android" class="rounded-lg sm:rounded-xl max-h-48 sm:max-h-56 w-auto max-w-full object-contain" loading="lazy">
                        </div>
                    </div>

                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 flex flex-col justify-between space-y-3 sm:space-y-4">
                        <div class="space-y-1.5 sm:space-y-2">
                            <div class="flex items-center gap-2.5 sm:gap-3">
                                <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-emerald-600 text-white flex items-center justify-center font-black text-xs sm:text-sm ec-step-badge shrink-0">2</span>
                                <h4 class="text-sm sm:text-base font-bold text-slate-900">Truy cập EasyConnect</h4>
                            </div>
                            <p class="text-xs sm:text-sm text-slate-600">
                                Nhập địa chỉ: <code class="px-1.5 py-0.5 rounded-md bg-slate-100 text-blue-700 font-mono text-[11px] sm:text-xs font-bold break-all">{{ installHost }}</code> vào thanh địa chỉ.
                            </p>
                        </div>
                        <div class="rounded-xl sm:rounded-2xl overflow-hidden border border-slate-100 bg-slate-50 p-2 flex justify-center">
                            <img src="/images/guide-install/android-step-2.png" alt="Bước 2: Nhập địa chỉ EasyConnect vào Chrome" class="rounded-lg sm:rounded-xl max-h-48 sm:max-h-56 w-auto max-w-full object-contain" loading="lazy">
                        </div>
                    </div>

                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 flex flex-col justify-between space-y-3 sm:space-y-4">
                        <div class="space-y-1.5 sm:space-y-2">
                            <div class="flex items-center gap-2.5 sm:gap-3">
                                <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-emerald-600 text-white flex items-center justify-center font-black text-xs sm:text-sm ec-step-badge shrink-0">3</span>
                                <h4 class="text-sm sm:text-base font-bold text-slate-900">Mở menu trình duyệt</h4>
                            </div>
                            <p class="text-xs sm:text-sm text-slate-600">
                                Nhấn vào biểu tượng <strong>ba chấm dọc (&vellip;)</strong> ở góc trên cùng bên phải màn hình Chrome.
                            </p>
                        </div>
                        <div class="rounded-xl sm:rounded-2xl overflow-hidden border border-slate-100 bg-slate-50 p-2 flex justify-center">
                            <img src="/images/guide-install/android-step-3.png" alt="Bước 3: Mở menu ba chấm dọc trên Chrome" class="rounded-lg sm:rounded-xl max-h-48 sm:max-h-56 w-auto max-w-full object-contain" loading="lazy">
                        </div>
                    </div>

                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 flex flex-col justify-between space-y-3 sm:space-y-4">
                        <div class="space-y-1.5 sm:space-y-2">
                            <div class="flex items-center gap-2.5 sm:gap-3">
                                <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-emerald-600 text-white flex items-center justify-center font-black text-xs sm:text-sm ec-step-badge shrink-0">4</span>
                                <h4 class="text-sm sm:text-base font-bold text-slate-900">Chọn "Thêm vào màn hình chính"</h4>
                            </div>
                            <p class="text-xs sm:text-sm text-slate-600">
                                Trong menu hiện ra, chọn dòng <strong>"Cài đặt ứng dụng"</strong> (Install app) hoặc <strong>"Thêm vào màn hình chính"</strong> (Add to Home screen).
                            </p>
                        </div>
                        <div class="rounded-xl sm:rounded-2xl overflow-hidden border border-slate-100 bg-slate-50 p-2 flex justify-center">
                            <img src="/images/guide-install/android-step-4.png" alt="Bước 4: Chọn Thêm vào màn hình chính" class="rounded-lg sm:rounded-xl max-h-48 sm:max-h-56 w-auto max-w-full object-contain" loading="lazy">
                        </div>
                    </div>

                </div>

                <div class="bg-slate-100 rounded-2xl sm:rounded-3xl p-4 sm:p-6 border border-slate-200 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-3 sm:gap-4">
                    <div class="flex items-center gap-3">
                        <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-slate-700 text-white flex items-center justify-center font-black text-xs sm:text-sm shrink-0">5 - 6</span>
                        <div>
                            <h4 class="text-xs sm:text-sm font-bold text-slate-900">Xác nhận và Hoàn tất</h4>
                            <p class="text-[11px] sm:text-xs md:text-sm text-slate-600 leading-relaxed">Nhấn <strong>"Cài đặt" / "Thêm"</strong> khi Chrome yêu cầu xác nhận. Sau đó trở về màn hình chính điện thoại, biểu tượng <strong>EasyConnect</strong> đã sẵn sàng để mở!</p>
                        </div>
                    </div>
                    <a href="/app" class="w-full sm:w-auto px-4 sm:px-5 py-2.5 rounded-xl font-bold bg-blue-600 hover:bg-blue-700 text-white text-xs shrink-0 transition text-center min-h-[44px] flex items-center justify-center">
                        Vào ứng dụng ngay
                    </a>
                </div>
            </section>

            <section v-if="activeGuide === 'android-samsung'" data-install-guide="android-samsung" class="space-y-4 sm:space-y-6">
                <div class="flex items-center gap-2.5 sm:gap-3">
                    <span class="flex items-center justify-center w-9 h-9 sm:w-10 sm:h-10 rounded-xl sm:rounded-2xl bg-indigo-100 text-indigo-800 font-black shrink-0 text-sm sm:text-base">
                        🌐
                    </span>
                    <div>
                        <h3 class="text-lg sm:text-2xl font-black text-slate-900 leading-tight">
                            Hướng dẫn cho Samsung Internet (Galaxy)
                        </h3>
                        <p class="text-xs sm:text-sm text-slate-500">
                            Dành riêng cho người dùng sử dụng trình duyệt Samsung Internet tích hợp sẵn trên các dòng máy Samsung.
                        </p>
                    </div>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-3 gap-4 sm:gap-6">

                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 space-y-3 sm:space-y-4">
                        <div class="flex items-center gap-2.5 sm:gap-3">
                            <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-indigo-600 text-white flex items-center justify-center font-black text-xs sm:text-sm shrink-0">1</span>
                            <h4 class="text-sm sm:text-base font-bold text-slate-900">Mở Samsung Internet</h4>
                        </div>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                            Mở ứng dụng <strong>Samsung Internet</strong> và truy cập địa chỉ <code class="text-blue-700 font-bold break-all">{{ installHost }}</code>.
                        </p>
                        <div class="rounded-xl sm:rounded-2xl p-3 sm:p-4 bg-indigo-50/50 border border-indigo-100 text-[11px] sm:text-xs text-indigo-900 leading-relaxed">
                            💡 Mẹo: Nếu trên thanh địa chỉ có hiển thị biểu tượng mũi tên tải xuống (↓), bạn có thể nhấn trực tiếp vào biểu tượng đó để cài đặt nhanh.
                        </div>
                    </div>

                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 space-y-3 sm:space-y-4">
                        <div class="flex items-center gap-2.5 sm:gap-3">
                            <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-indigo-600 text-white flex items-center justify-center font-black text-xs sm:text-sm shrink-0">2</span>
                            <h4 class="text-sm sm:text-base font-bold text-slate-900">Nhấn Menu ba gạch</h4>
                        </div>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                            Nhấn vào biểu tượng <strong>menu ba gạch ngang (&equiv;)</strong> ở góc dưới cùng bên phải màn hình.
                        </p>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                            Tìm và chọn mục <strong>"Thêm trang vào"</strong> (Add page to).
                        </p>
                    </div>

                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 space-y-3 sm:space-y-4">
                        <div class="flex items-center gap-2.5 sm:gap-3">
                            <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-indigo-600 text-white flex items-center justify-center font-black text-xs sm:text-sm shrink-0">3</span>
                            <h4 class="text-sm sm:text-base font-bold text-slate-900">Chọn "Màn hình Chờ"</h4>
                        </div>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                            Chọn <strong>"Màn hình Chờ"</strong> (hoặc "Màn hình chính / Cài đặt ứng dụng").
                        </p>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                            Nhấn <strong>"Thêm"</strong> để hoàn tất. Biểu tượng EasyConnect sẽ xuất hiện trên màn hình chờ điện thoại của bạn.
                        </p>
                    </div>
                </div>
            </section>

            <section v-if="activeGuide === 'android-other'" data-install-guide="android-other" class="space-y-4 sm:space-y-6">
                <div class="flex items-center gap-2.5 sm:gap-3">
                    <span class="flex items-center justify-center w-9 h-9 sm:w-10 sm:h-10 rounded-xl sm:rounded-2xl bg-amber-100 text-amber-800 font-black shrink-0 text-sm sm:text-base">
                        ⚡
                    </span>
                    <div>
                        <h3 class="text-lg sm:text-2xl font-black text-slate-900 leading-tight">
                            Hướng dẫn cho Android (Trình duyệt khác hoặc Zalo / FB)
                        </h3>
                        <p class="text-xs sm:text-sm text-slate-500">
                            Dành cho Cốc Cốc, Firefox, Opera, hoặc khi mở link từ Zalo, Messenger, Facebook.
                        </p>
                    </div>
                </div>

                <div class="p-4 sm:p-5 rounded-2xl sm:rounded-3xl bg-amber-50 border border-amber-200 text-amber-900 text-xs sm:text-sm space-y-1.5 sm:space-y-2">
                    <div class="font-bold flex items-center gap-2">
                        <span>⚠️ Nếu đang mở trong Zalo hoặc Facebook:</span>
                    </div>
                    <p class="text-xs sm:text-sm leading-relaxed">
                        Trình duyệt nội bộ của Zalo/Facebook không hỗ trợ cài đặt ứng dụng ra màn hình chính. Bạn hãy nhấn vào biểu tượng <strong>ba chấm (&vellip;)</strong> ở góc trên bên phải màn hình Zalo &rarr; chọn <strong>"Mở bằng trình duyệt ngoài"</strong> (hoặc "Mở bằng Chrome") để tiếp tục cài đặt.
                    </p>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-3 gap-4 sm:gap-6">
                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 space-y-2 sm:space-y-3">
                        <div class="flex items-center gap-2.5 sm:gap-3">
                            <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-amber-600 text-white flex items-center justify-center font-black text-xs sm:text-sm shrink-0">1</span>
                            <h4 class="text-sm sm:text-base font-bold text-slate-900">Mở Menu trình duyệt</h4>
                        </div>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                            Mở menu cài đặt của trình duyệt (thường là biểu tượng ba chấm hoặc thanh menu dưới cùng).
                        </p>
                    </div>

                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 space-y-2 sm:space-y-3">
                        <div class="flex items-center gap-2.5 sm:gap-3">
                            <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-amber-600 text-white flex items-center justify-center font-black text-xs sm:text-sm shrink-0">2</span>
                            <h4 class="text-sm sm:text-base font-bold text-slate-900">Thêm vào màn hình chính</h4>
                        </div>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                            Tìm tùy chọn có tên <strong>"Thêm vào Màn hình chính"</strong>, <strong>"Cài đặt ứng dụng"</strong> hoặc <strong>"Tạo lối tắt"</strong>.
                        </p>
                    </div>

                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 space-y-2 sm:space-y-3">
                        <div class="flex items-center gap-2.5 sm:gap-3">
                            <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-amber-600 text-white flex items-center justify-center font-black text-xs sm:text-sm shrink-0">3</span>
                            <h4 class="text-sm sm:text-base font-bold text-slate-900">Xác nhận Thêm</h4>
                        </div>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                            Nhấn xác nhận <strong>"Thêm"</strong>. Biểu tượng EasyConnect sẽ xuất hiện ngoài màn hình chính để sử dụng.
                        </p>
                    </div>
                </div>
            </section>

            <section v-if="activeGuide === 'ios-safari'" data-install-guide="ios-safari" class="space-y-4 sm:space-y-6">
                <div class="flex items-center gap-2.5 sm:gap-3">
                    <span class="flex items-center justify-center w-9 h-9 sm:w-10 sm:h-10 rounded-xl sm:rounded-2xl bg-blue-100 text-blue-800 font-black shrink-0 text-sm sm:text-base">
                        🍎
                    </span>
                    <div>
                        <h3 class="text-lg sm:text-2xl font-black text-slate-900 leading-tight">
                            Hướng dẫn cho iPhone & iPad – Trình duyệt Safari
                        </h3>
                        <p class="text-xs sm:text-sm text-slate-500">
                            Quy trình chuẩn mực và tối ưu nhất của hệ điều hành iOS / iPadOS từ Apple.
                        </p>
                    </div>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-2 gap-4 sm:gap-6">

                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 flex flex-col justify-between space-y-3 sm:space-y-4">
                        <div class="space-y-1.5 sm:space-y-2">
                            <div class="flex items-center gap-2.5 sm:gap-3">
                                <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-blue-600 text-white flex items-center justify-center font-black text-xs sm:text-sm ec-step-badge shrink-0">1</span>
                                <h4 class="text-sm sm:text-base font-bold text-slate-900">Mở trình duyệt Safari</h4>
                            </div>
                            <p class="text-xs sm:text-sm text-slate-600">
                                Trên iPhone hoặc iPad, tìm và mở ứng dụng <strong>Safari</strong> (biểu tượng chiếc la bàn màu xanh).
                            </p>
                        </div>
                        <div class="rounded-xl sm:rounded-2xl overflow-hidden border border-slate-100 bg-slate-50 p-2 flex justify-center">
                            <img src="/images/guide-install/ios-step-1.png" alt="Bước 1: Mở Safari trên iPhone" class="rounded-lg sm:rounded-xl max-h-48 sm:max-h-56 w-auto max-w-full object-contain" loading="lazy">
                        </div>
                    </div>

                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 flex flex-col justify-between space-y-3 sm:space-y-4">
                        <div class="space-y-1.5 sm:space-y-2">
                            <div class="flex items-center gap-2.5 sm:gap-3">
                                <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-blue-600 text-white flex items-center justify-center font-black text-xs sm:text-sm ec-step-badge shrink-0">2</span>
                                <h4 class="text-sm sm:text-base font-bold text-slate-900">Truy cập EasyConnect</h4>
                            </div>
                            <p class="text-xs sm:text-sm text-slate-600">
                                Nhập địa chỉ: <code class="px-1.5 py-0.5 rounded-md bg-slate-100 text-blue-700 font-mono text-[11px] sm:text-xs font-bold break-all">{{ installHost }}</code> vào thanh địa chỉ Safari.
                            </p>
                        </div>
                        <div class="rounded-xl sm:rounded-2xl overflow-hidden border border-slate-100 bg-slate-50 p-2 flex justify-center">
                            <img src="/images/guide-install/ios-step-2.png" alt="Bước 2: Nhập địa chỉ EasyConnect vào Safari" class="rounded-lg sm:rounded-xl max-h-48 sm:max-h-56 w-auto max-w-full object-contain" loading="lazy">
                        </div>
                    </div>

                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 flex flex-col justify-between space-y-3 sm:space-y-4">
                        <div class="space-y-1.5 sm:space-y-2">
                            <div class="flex items-center gap-2.5 sm:gap-3">
                                <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-blue-600 text-white flex items-center justify-center font-black text-xs sm:text-sm ec-step-badge shrink-0">3</span>
                                <h4 class="text-sm sm:text-base font-bold text-slate-900">Nhấn nút Chia sẻ</h4>
                            </div>
                            <p class="text-xs sm:text-sm text-slate-600">
                                Nhấn vào biểu tượng <strong>Chia sẻ (hình vuông có mũi tên chỉ lên ⎋)</strong> ở thanh công cụ phía dưới màn hình iPhone (hoặc ở góc trên đối với iPad).
                            </p>
                        </div>
                        <div class="rounded-xl sm:rounded-2xl overflow-hidden border border-slate-100 bg-slate-50 p-2 flex justify-center">
                            <img src="/images/guide-install/ios-step-3.png" alt="Bước 3: Nhấn biểu tượng Chia sẻ ở dưới màn hình Safari" class="rounded-lg sm:rounded-xl max-h-48 sm:max-h-56 w-auto max-w-full object-contain" loading="lazy">
                        </div>
                    </div>

                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 flex flex-col justify-between space-y-3 sm:space-y-4">
                        <div class="space-y-1.5 sm:space-y-2">
                            <div class="flex items-center gap-2.5 sm:gap-3">
                                <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-blue-600 text-white flex items-center justify-center font-black text-xs sm:text-sm ec-step-badge shrink-0">4</span>
                                <h4 class="text-sm sm:text-base font-bold text-slate-900">Chọn "Thêm vào Màn hình chính"</h4>
                            </div>
                            <p class="text-xs sm:text-sm text-slate-600">
                                Trong menu tùy chọn hiện lên, cuộn xuống và nhấn chọn <strong>"Thêm vào Màn hình chính"</strong> (Add to Home Screen có biểu tượng dấu cộng ➕).
                            </p>
                        </div>
                        <div class="rounded-xl sm:rounded-2xl overflow-hidden border border-slate-100 bg-slate-50 p-2 flex justify-center">
                            <img src="/images/guide-install/ios-step-4.png" alt="Bước 4: Chọn Thêm vào Màn hình chính" class="rounded-lg sm:rounded-xl max-h-48 sm:max-h-56 w-auto max-w-full object-contain" loading="lazy">
                        </div>
                    </div>

                </div>

                <div class="bg-blue-50 rounded-2xl sm:rounded-3xl p-4 sm:p-6 border border-blue-200 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-3 sm:gap-4">
                    <div class="flex items-center gap-3">
                        <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-blue-700 text-white flex items-center justify-center font-black text-xs sm:text-sm shrink-0">5 - 6</span>
                        <div>
                            <h4 class="text-xs sm:text-sm font-bold text-blue-950">Xác nhận "Thêm" và Hoàn tất</h4>
                            <p class="text-[11px] sm:text-xs md:text-sm text-blue-800 leading-relaxed">Kiểm tra tên EasyConnect và nhấn nút <strong>"Thêm" (Add)</strong> ở góc trên bên phải màn hình. Biểu tượng <strong>EasyConnect</strong> sẽ xuất hiện trên màn hình chính iPhone / iPad của bạn!</p>
                        </div>
                    </div>
                    <a href="/app" class="w-full sm:w-auto px-4 sm:px-5 py-2.5 rounded-xl font-bold bg-blue-600 hover:bg-blue-700 text-white text-xs shrink-0 transition text-center min-h-[44px] flex items-center justify-center">
                        Vào ứng dụng ngay
                    </a>
                </div>
            </section>

            <section v-if="activeGuide === 'ios-other'" data-install-guide="ios-other" class="space-y-4 sm:space-y-6">
                <div class="flex items-center gap-2.5 sm:gap-3">
                    <span class="flex items-center justify-center w-9 h-9 sm:w-10 sm:h-10 rounded-xl sm:rounded-2xl bg-amber-100 text-amber-800 font-black shrink-0 text-sm sm:text-base">
                        📱
                    </span>
                    <div>
                        <h3 class="text-lg sm:text-2xl font-black text-slate-900 leading-tight">
                            Hướng dẫn cho iPhone & iPad (Chrome / Trình duyệt khác)
                        </h3>
                        <p class="text-xs sm:text-sm text-slate-500">
                            Khuyến nghị mở bằng Safari để trải nghiệm quy trình chuẩn mực và ổn định nhất của iOS.
                        </p>
                    </div>
                </div>

                <div class="bg-gradient-to-r from-blue-50 to-indigo-50 rounded-2xl sm:rounded-3xl p-4 sm:p-6 border border-blue-200 space-y-3 sm:space-y-4">
                    <div class="space-y-1">
                        <h4 class="text-xs sm:text-base font-bold text-slate-900">1. Khuyến nghị: Mở trang bằng Safari</h4>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                            Để tạo biểu tượng Web App đẹp nhất trên iOS, bạn nên sao chép đường dẫn EasyConnect và dán vào trình duyệt Safari:
                        </p>
                    </div>

                    <div class="flex flex-col sm:flex-row items-stretch sm:items-center gap-2 max-w-lg">
                        <div class="w-full px-3 py-2 sm:px-3.5 sm:py-2.5 rounded-xl bg-white border border-slate-300 text-xs sm:text-sm font-mono text-slate-700 select-all overflow-hidden text-ellipsis break-all">
                            {{ installOrigin }}
                        </div>
                        <button
                            type="button"
                            @click="copyUrl"
                            class="w-full sm:w-auto px-4 sm:px-5 py-2.5 rounded-xl text-xs sm:text-sm font-bold text-white bg-blue-600 hover:bg-blue-700 shadow-sm transition shrink-0 min-h-[44px] flex items-center justify-center gap-1.5"
                        >
                            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z"/></svg>
                            <span>{{ copySuccess ? 'Đã sao chép!' : 'Sao chép link' }}</span>
                        </button>
                    </div>
                    <p v-show="copyError" role="alert" class="text-xs font-semibold text-red-700">Không thể sao chép liên kết. Hãy chọn và sao chép địa chỉ ở trên.</p>
                    <p v-show="copySuccess" role="status" class="text-xs font-semibold text-emerald-600">
                        ✓ Đã sao chép link! Giờ bạn hãy mở Safari, dán link vào thanh địa chỉ và làm theo hướng dẫn Safari.
                    </p>
                </div>

                <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 space-y-3 sm:space-y-4">
                    <h4 class="text-sm sm:text-base font-bold text-slate-900">2. Hoặc cài đặt trực tiếp trên Chrome (iOS 16.4+)</h4>
                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                        Nếu bạn đang sử dụng Google Chrome trên iOS phiên bản mới:
                    </p>
                    <ol class="list-decimal list-inside space-y-1.5 sm:space-y-2 text-xs sm:text-sm text-slate-700 pl-1 leading-relaxed">
                        <li>Nhấn vào biểu tượng <strong>Chia sẻ</strong> (ở góc trên bên phải thanh địa chỉ Chrome) hoặc biểu tượng <strong>menu ba chấm (...)</strong>.</li>
                        <li>Cuộn xuống danh sách tùy chọn và tìm mục <strong>"Thêm vào Màn hình chính"</strong> (Add to Home Screen).</li>
                        <li>Nhấn <strong>"Thêm"</strong> ở góc trên bên phải để hoàn tất.</li>
                    </ol>
                    <div class="pt-1 sm:pt-2">
                        <button type="button" @click="selectGuide('ios-safari')" class="text-xs font-bold text-blue-600 hover:underline">
                            &rarr; Chuyển sang xem toàn bộ các bước minh họa trên Safari
                        </button>
                    </div>
                </div>
            </section>

            <section v-if="activeGuide === 'desktop'" data-install-guide="desktop" class="space-y-4 sm:space-y-6">
                <div class="flex items-center gap-2.5 sm:gap-3">
                    <span class="flex items-center justify-center w-9 h-9 sm:w-10 sm:h-10 rounded-xl sm:rounded-2xl bg-slate-200 text-slate-800 font-black shrink-0 text-sm sm:text-base">
                        💻
                    </span>
                    <div>
                        <h3 class="text-lg sm:text-2xl font-black text-slate-900 leading-tight">
                            Hướng dẫn cài đặt trên Máy tính (Windows & macOS)
                        </h3>
                        <p class="text-xs sm:text-sm text-slate-500">
                            Cài đặt EasyConnect thành ứng dụng độc lập trên máy tính hoặc quét mã QR để mở trên điện thoại.
                        </p>
                    </div>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-2 gap-4 sm:gap-6">

                    <div class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 space-y-3 sm:space-y-4 flex flex-col justify-between">
                        <div class="space-y-2 sm:space-y-3">
                            <span class="inline-flex items-center gap-1.5 px-2.5 sm:px-3 py-0.5 sm:py-1 rounded-full text-[11px] sm:text-xs font-bold bg-blue-50 text-blue-700 border border-blue-200">
                                🖥️ Cài đặt trên máy tính (Chrome & Edge)
                            </span>
                            <h4 class="text-sm sm:text-base font-bold text-slate-900">Mở EasyConnect trong cửa sổ riêng</h4>
                            <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                Khi dùng Google Chrome hoặc Microsoft Edge trên máy tính, bạn có thể biến EasyConnect thành một phần mềm riêng biệt không vướng thanh địa chỉ:
                            </p>
                            <ul class="list-disc list-inside space-y-1 sm:space-y-1.5 text-xs sm:text-sm text-slate-700 leading-relaxed">
                                <li>Nhấn vào biểu tượng <strong>"Cài đặt EasyConnect" (hình màn hình máy tính có mũi tên ↓)</strong> nằm ở góc bên phải thanh địa chỉ trình duyệt.</li>
                                <li>Hoặc nhấn menu ba chấm (&vellip;) &rarr; chọn <strong>"Cài đặt EasyConnect..."</strong></li>
                                <li>Nhấn <strong>"Cài đặt"</strong> để tạo lối tắt trên màn hình Desktop và thanh Taskbar.</li>
                            </ul>
                        </div>

                        <div class="pt-2">
                            <button
                                v-show="canPromptInstall && installState === 'idle'"

                                @click="triggerInstallPrompt()"
                                type="button"
                                class="w-full py-2.5 px-4 rounded-xl font-bold bg-blue-600 hover:bg-blue-700 text-white text-xs sm:text-sm shadow-sm transition min-h-[44px]"
                            >
                                Cài đặt EasyConnect ngay trên máy tính
                            </button>
                        </div>
                    </div>

                    <div class="bg-gradient-to-b from-blue-50/60 to-white rounded-2xl sm:rounded-3xl border border-blue-200 shadow-sm p-4 sm:p-6 space-y-3 sm:space-y-4 text-center flex flex-col justify-between">
                        <div v-if="installHost === 'connect.easycheck.io.vn'" class="space-y-1.5 sm:space-y-2">
                            <span class="inline-flex items-center gap-1.5 px-2.5 sm:px-3 py-0.5 sm:py-1 rounded-full text-[11px] sm:text-xs font-bold bg-emerald-50 text-emerald-700 border border-emerald-200">
                                📱 Mở ngay trên Điện thoại
                            </span>
                            <h4 class="text-sm sm:text-base font-bold text-slate-900">Quét mã QR bằng Camera điện thoại</h4>
                            <p class="text-xs text-slate-500 leading-relaxed">
                                Dùng camera điện thoại để quét mã QR bên dưới để mở thẳng trang hướng dẫn trên điện thoại của bạn.
                            </p>
                        </div>

                        <div v-if="installHost === 'connect.easycheck.io.vn'" class="p-3 sm:p-4 bg-white rounded-2xl shadow-sm border border-slate-200 inline-block mx-auto max-w-full">
                            <img src="/images/guide-install/guide-qr.png" alt="QR Code mở hướng dẫn EasyConnect trên điện thoại" class="w-32 h-32 sm:w-40 sm:h-40 object-contain mx-auto max-w-full" width="160" height="160" loading="lazy">
                            <span class="text-[11px] font-mono text-slate-500 block mt-2 break-all">connect.easycheck.io.vn</span>
                        </div>
                        <div v-else class="space-y-2">
                            <h4 class="text-sm sm:text-base font-bold text-slate-900">Mở hướng dẫn trên điện thoại</h4>
                            <p class="text-sm font-medium text-slate-700 select-all break-all">{{ installOrigin }}/huong-dan-cai-dat</p>
                        </div>

                        <div class="text-xs text-slate-500 leading-relaxed">
                            Hoặc bạn có thể chọn tab <button type="button" @click="selectGuide('android-chrome')" class="text-blue-600 font-bold hover:underline">Android</button> hoặc <button type="button" @click="selectGuide('ios-safari')" class="text-blue-600 font-bold hover:underline">iPhone</button> ở trên để xem trước các bước.
                        </div>
                    </div>

                </div>
            </section>

            <section class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 md:p-10 space-y-6 sm:space-y-8">
                <div class="text-center space-y-1.5 sm:space-y-2 max-w-2xl mx-auto">
                    <div class="inline-flex items-center gap-1.5 sm:gap-2 px-2.5 sm:px-3 py-0.5 sm:py-1 rounded-full bg-emerald-50 border border-emerald-200 text-[11px] sm:text-xs font-bold text-emerald-700 uppercase tracking-wider">
                        <span class="w-2 h-2 rounded-full bg-emerald-600"></span>
                        KẾT QUẢ THÀNH CÔNG
                    </div>
                    <h2 class="text-xl sm:text-2xl md:text-3xl font-black text-slate-900 uppercase leading-tight">
                        SAU KHI THÊM EASYCONNECT VÀO MÀN HÌNH CHÍNH
                    </h2>
                    <p class="text-xs sm:text-sm md:text-base text-slate-600 leading-relaxed px-1">
                        Biểu tượng <strong>EasyConnect</strong> sẽ xuất hiện trên màn hình chính của điện thoại. Nhấn vào biểu tượng để truy cập hệ thống nhanh chóng.
                    </p>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-2 gap-4 sm:gap-8 items-center pt-2">

                    <div class="bg-gradient-to-b from-slate-50 to-white rounded-2xl sm:rounded-3xl border border-slate-200 p-4 sm:p-6 text-center space-y-3 sm:space-y-4">
                        <div class="inline-flex items-center gap-1.5 sm:gap-2 px-2.5 sm:px-3 py-1 rounded-full bg-emerald-100 text-emerald-800 font-black text-[11px] sm:text-xs uppercase tracking-wider">
                            🤖 KẾT QUẢ TRÊN ANDROID
                        </div>
                        <p class="text-[11px] sm:text-xs text-slate-500">Biểu tượng EasyConnect xuất hiện giữa các ứng dụng trên màn hình chính Android</p>

                        <div class="rounded-xl sm:rounded-2xl overflow-hidden border border-slate-200/80 shadow-md bg-slate-900 p-1 flex justify-center">
                            <img src="/images/guide-install/result-android.png" alt="Kết quả biểu tượng EasyConnect trên màn hình chính Android" class="w-full h-auto object-cover rounded-lg sm:rounded-xl" loading="lazy">
                        </div>

                        <div class="flex items-center justify-center gap-2 text-xs font-bold text-emerald-700">
                            <span>👉 Nhấn vào biểu tượng EasyConnect để mở ngay</span>
                        </div>
                    </div>

                    <div class="bg-gradient-to-b from-slate-50 to-white rounded-2xl sm:rounded-3xl border border-slate-200 p-4 sm:p-6 text-center space-y-3 sm:space-y-4">
                        <div class="inline-flex items-center gap-1.5 sm:gap-2 px-2.5 sm:px-3 py-1 rounded-full bg-blue-100 text-blue-800 font-black text-[11px] sm:text-xs uppercase tracking-wider">
                            🍎 KẾT QUẢ TRÊN IOS (IPHONE / IPAD)
                        </div>
                        <p class="text-[11px] sm:text-xs text-slate-500">Biểu tượng EasyConnect hiển thị sắc nét như ứng dụng cài đặt từ App Store</p>

                        <div class="rounded-2xl overflow-hidden border border-slate-200/80 shadow-md bg-slate-900 p-1 flex justify-center">
                            <img src="/images/guide-install/result-ios.png" alt="Kết quả biểu tượng EasyConnect trên màn hình chính iOS iPhone" class="w-full h-auto object-cover rounded-lg sm:rounded-xl" loading="lazy">
                        </div>

                        <div class="flex items-center justify-center gap-2 text-xs font-bold text-blue-700">
                            <span>👉 Nhấn vào biểu tượng EasyConnect để mở ngay</span>
                        </div>
                    </div>

                </div>

                <div class="grid grid-cols-2 sm:grid-cols-4 gap-2.5 sm:gap-4 pt-4 border-t border-slate-100">
                    <div class="p-3 sm:p-4 rounded-xl sm:rounded-2xl bg-slate-50 text-center space-y-1">
                        <span class="text-xl sm:text-2xl">⚡</span>
                        <div class="text-xs sm:text-sm font-bold text-slate-900 leading-tight">Truy cập 1 chạm</div>
                        <p class="text-[10px] sm:text-[11px] text-slate-500 leading-tight">Mở tức thì, không cần gõ link hay tìm trình duyệt</p>
                    </div>

                    <div class="p-3 sm:p-4 rounded-xl sm:rounded-2xl bg-slate-50 text-center space-y-1">
                        <span class="text-xl sm:text-2xl">📱</span>
                        <div class="text-xs sm:text-sm font-bold text-slate-900 leading-tight">Toàn màn hình</div>
                        <p class="text-[10px] sm:text-[11px] text-slate-500 leading-tight">Trải nghiệm chuẩn App, không bị thanh công cụ che chắn</p>
                    </div>

                    <div class="p-3 sm:p-4 rounded-xl sm:rounded-2xl bg-slate-50 text-center space-y-1">
                        <span class="text-xl sm:text-2xl">🔒</span>
                        <div class="text-xs sm:text-sm font-bold text-slate-900 leading-tight">Tự nhớ đăng nhập</div>
                        <p class="text-[10px] sm:text-[11px] text-slate-500 leading-tight">Duy trì phiên an toàn, không phải nhập lại mật khẩu</p>
                    </div>

                    <div class="p-3 sm:p-4 rounded-xl sm:rounded-2xl bg-slate-50 text-center space-y-1">
                        <span class="text-xl sm:text-2xl">💾</span>
                        <div class="text-xs sm:text-sm font-bold text-slate-900 leading-tight">Siêu nhẹ máy</div>
                        <p class="text-[10px] sm:text-[11px] text-slate-500 leading-tight">Dung lượng dưới 1 MB, không tốn bộ nhớ điện thoại</p>
                    </div>
                </div>

            </section>

            <section class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 md:p-10 space-y-4 sm:space-y-6">
                <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 sm:gap-4">
                    <div>
                        <div class="inline-flex items-center gap-1.5 sm:gap-2 text-[11px] sm:text-xs font-bold uppercase tracking-wider text-blue-600 mb-1">
                            <span class="w-2 h-2 rounded-full bg-blue-600"></span>
                            TỔNG QUAN HƯỚNG DẪN BẰNG HÌNH ẢNH
                        </div>
                        <h2 class="text-lg sm:text-2xl font-black text-slate-900 leading-tight">
                            Poster hướng dẫn nhanh (Tải về & Chia sẻ)
                        </h2>
                        <p class="text-xs sm:text-sm text-slate-500 leading-relaxed">
                            Thầy cô và trung tâm có thể tải ảnh này để gửi vào nhóm Zalo lớp học cho phụ huynh và học sinh.
                        </p>
                    </div>

                    <div class="flex flex-col min-[480px]:flex-row items-stretch min-[480px]:items-center gap-2 self-stretch sm:self-auto shrink-0">
                        <button
                            type="button"
                            @click="openPoster"
                            class="w-full min-[480px]:w-auto px-4 py-2.5 rounded-xl font-bold text-xs sm:text-sm text-slate-700 bg-slate-100 hover:bg-slate-200 transition min-h-[44px] flex items-center justify-center"
                        >
                            🔍 Phóng to ảnh
                        </button>
                        <a
                            href="/images/easyconnect-install-guide-infographic.jpg"
                            download="Huong-dan-cai-dat-EasyConnect.jpg"
                            class="w-full min-[480px]:w-auto px-4 py-2.5 rounded-xl font-bold text-xs sm:text-sm text-white bg-blue-600 hover:bg-blue-700 shadow-sm transition min-h-[44px] flex items-center justify-center gap-1.5"
                        >
                            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4"/></svg>
                            <span>Tải ảnh về máy</span>
                        </a>
                    </div>
                </div>

                <button type="button" aria-label="Phóng to poster hướng dẫn" class="relative block w-full overflow-hidden rounded-xl border border-slate-200 bg-slate-100 sm:rounded-2xl group" @click="openPoster">
                    <img
                        src="/images/easyconnect-install-guide-infographic.jpg"
                        alt="Poster Hướng dẫn cài đặt EasyConnect lên màn hình điện thoại Web App"
                        class="w-full h-auto object-contain transition-transform duration-300 group-hover:scale-[1.01]"
                        loading="lazy"
                        width="1024"
                        height="768"
                    >
                    <div class="absolute inset-0 bg-slate-900/10 opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center">
                        <span class="px-3.5 py-2 rounded-xl bg-slate-900/80 text-white text-xs font-bold backdrop-blur-xs text-center">
                            Nhấn để phóng to toàn màn hình
                        </span>
                    </div>
                </button>
            </section>

            <dialog ref="posterDialog" aria-label="Poster hướng dẫn cài đặt" class="install-poster rounded-2xl bg-transparent">
                <div class="relative max-w-5xl max-h-[90vh] w-full flex flex-col items-center">
                    <button
                        type="button"
                        @click="posterDialog?.close()"
                        autofocus class="absolute right-2 top-2 bg-slate-900/80 text-white font-bold text-xs sm:text-sm hover:bg-white/30 px-3 py-1.5 rounded-xl transition"
                    >
                        ✕ Đóng (Esc)
                    </button>
                    <img
                        src="/images/easyconnect-install-guide-infographic.jpg"
                        alt="Poster toàn màn hình"
                        class="max-h-[85vh] w-auto max-w-full object-contain rounded-xl sm:rounded-2xl shadow-2xl"
                    >
                </div>
            </dialog>

            <section class="bg-white rounded-2xl sm:rounded-3xl border border-slate-200/90 shadow-sm p-4 sm:p-6 md:p-10 space-y-4 sm:space-y-6">
                <div class="space-y-1">
                    <div class="inline-flex items-center gap-1.5 sm:gap-2 text-[11px] sm:text-xs font-bold uppercase tracking-wider text-blue-600 mb-1">
                        <span class="w-2 h-2 rounded-full bg-blue-600"></span>
                        GIẢI ĐÁP THẮC MẮC
                    </div>
                    <h2 class="text-lg sm:text-2xl font-black text-slate-900 leading-tight">
                        Câu hỏi thường gặp về Web App EasyConnect
                    </h2>
                </div>

                <div class="divide-y divide-slate-100">
                    <details v-for="(question, index) in questions" :key="question.q" :open="index === 0" class="install-question py-3 sm:py-4">
                        <summary class="flex min-h-[44px] w-full cursor-pointer items-center justify-between gap-3 text-left text-xs font-bold text-slate-900 hover:text-blue-600 sm:gap-4 sm:text-base">
                            <span class="leading-snug">{{ question.q }}</span>
                            <svg aria-hidden="true" class="h-4 w-4 shrink-0 text-slate-400 transition-transform sm:h-5 sm:w-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7" />
                            </svg>
                        </summary>
                        <p class="mt-2 pl-0.5 text-xs leading-relaxed text-slate-600 sm:pl-1 sm:text-sm">{{ question.a }}</p>
                    </details>
                </div>
            </section>

        </div>
    </main>

    <HomeFooter />
  </div>
</template>

<style scoped>
.ec-step-badge { box-shadow: 0 4px 14px rgb(8 119 237 / 35%); }
.ec-brand-glow { box-shadow: 0 20px 40px -15px rgb(8 119 237 / 25%); }
.ec-phone-frame {
  border: 6px solid #1e293b;
  border-radius: 28px;
  box-shadow: 0 25px 50px -12px rgb(15 23 42 / 25%);
  overflow: hidden;
  background: white;
}
.install-poster::backdrop { background: rgb(2 6 23 / 90%); }
.install-question summary { list-style: none; }
.install-question summary::-webkit-details-marker { display: none; }
.install-question[open] summary svg { transform: rotate(180deg); }
</style>
