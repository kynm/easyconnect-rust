<template>
  <div class="min-h-screen bg-slate-50 text-slate-900">
    <header class="sticky top-0 z-30 border-b border-slate-200 bg-white/95 backdrop-blur">
      <div class="mx-auto flex h-16 max-w-6xl items-center justify-between px-4">
        <router-link to="/" class="flex items-center gap-2.5">
          <img src="/images/logo-ui.webp" alt="EasyConnect" class="h-9 w-auto" />
          <span class="text-lg font-bold tracking-tight text-blue-600">EasyConnect</span>
        </router-link>
        <div class="flex items-center gap-3">
          <router-link
            to="/login"
            class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white hover:bg-blue-700"
          >
            Đăng nhập
          </router-link>
        </div>
      </div>
    </header>

    <main class="mx-auto max-w-6xl px-4 py-12">
      <section class="ec-banner-gradient rounded-2xl p-6 sm:p-10">
        <h1 class="text-2xl font-extrabold tracking-tight text-slate-900 sm:text-4xl">
          Nền tảng quản lý lớp học, học liệu &amp; kiểm tra trực tuyến độc lập
        </h1>
        <p class="mt-4 max-w-2xl text-base text-slate-600">
          Quản lý lớp học, giao bài tập, ngân hàng câu hỏi, đề kiểm tra trực tuyến với đồng hồ máy chủ
          và kết nối Google Drive cá nhân dành cho giáo viên và học sinh.
        </p>
        <div class="mt-6 flex flex-wrap gap-3">
          <router-link
            to="/login"
            class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-600 px-6 text-sm font-semibold text-white shadow-sm hover:bg-blue-700"
          >
            Bắt đầu ngay
          </router-link>
        </div>
      </section>
    </main>
  </div>
</template>
