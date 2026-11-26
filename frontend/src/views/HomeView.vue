<script setup lang="ts">
import HomeHeader from '../components/HomeHeader.vue'
import HomeFooter from '../components/HomeFooter.vue'
import '../assets/home-reference.css'
import FaqAccordion from '../components/FaqAccordion.vue'

const homeFaqs = [
  {
    q: "EasyConnect là gì?",
    a: "EasyConnect là nền tảng quản lý quá trình học tập dành cho giáo viên, học sinh và trung tâm. Hệ thống tập trung lớp học, tài liệu, bài kiểm tra trực tuyến và theo dõi kết quả học tập vào một không gian thống nhất — giúp giáo viên giảm công việc quản lý, tập trung vào chuyên môn giảng dạy."
  },
  {
    q: "EasyConnect phù hợp với những ai?",
    a: "EasyConnect được thiết kế cho giáo viên cá nhân muốn tổ chức lớp học và tài liệu khoa học, trung tâm giáo dục muốn theo dõi kết quả học tập học sinh, và các lớp học muốn sử dụng kiểm tra trực tuyến thay thế các công cụ rời rạc như Google Forms hay Excel."
  },
  {
    q: "Hệ thống hỗ trợ những dạng câu hỏi kiểm tra nào?",
    a: "EasyConnect hỗ trợ đa dạng dạng câu hỏi: trắc nghiệm một đáp án, trắc nghiệm nhiều đáp án, đúng/sai, điền đáp án, ghép nối, câu trả lời ngắn, và câu hỏi có hình ảnh hoặc âm thanh đa phương tiện."
  },
  {
    q: "Học sinh có thể làm bài kiểm tra trên điện thoại không?",
    a: "Có. EasyConnect được thiết kế theo hướng mobile-first, tối ưu hoàn toàn cho điện thoại, máy tính bảng và máy tính. Giao diện kiểm tra ưu tiên câu hỏi rõ ràng, chữ dễ đọc, thao tác ít, tự động lưu bài và điều hướng nhanh để học sinh tập trung vào bài làm."
  },
  {
    q: "Kết quả kiểm tra có được phân tích chi tiết không?",
    a: "Có. Thay vì chỉ hiển thị điểm số, EasyConnect giúp giáo viên biết học sinh làm tốt nội dung nào, sai nhiều ở nội dung nào, nội dung nào cả lớp đang gặp khó khăn và nội dung nào cần ôn tập lại."
  },
  {
    q: "Dữ liệu học tập và học liệu có được đồng bộ về Google Drive cá nhân không?",
    a: "Có. Với thông điệp “Dữ liệu của bạn – Bạn toàn quyền làm chủ”, EasyConnect hỗ trợ giáo viên kết nối Google Drive cá nhân để chủ động đồng bộ tài liệu, giáo án, tệp đính kèm bảng tin và sao lưu dữ liệu lớp học vào không gian do chính bạn quản lý."
  }
]

</script>

<template>
  <div class="ec-home-page">
    <a href="#ec-home-content" class="ec-skip-link">Đến nội dung chính</a>
    <HomeHeader />
    <main id="ec-home-content" tabindex="-1">
    <section class="ec-home-hero">
        <div class="ec-home-container ec-hero-grid">
            <div class="ec-hero-copy">
                <div class="ec-hero-badge">NỀN TẢNG QUẢN LÝ LỚP HỌC HIỆN ĐẠI</div>
                <h1><span>EasyConnect – Quản lý lớp học dễ dàng</span><span>Kết nối giáo viên – học sinh</span><span class="ec-hero-blue">Theo dõi tiến bộ mỗi ngày</span></h1>
                <p>EasyConnect giúp giáo viên tổ chức lớp học, chia sẻ tài liệu, giao bài tập, kiểm tra trực tuyến và theo dõi kết quả học tập của học sinh trên một nền tảng duy nhất.</p>
                <div class="ec-hero-actions">
                    <a href="/app" class="ec-primary"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 7V3h8v4M3 7h18v14H3V7Zm0 5a24 24 0 0 0 18 0M10 12h4v4h-4v-4Z" /></svg>
    Vào Không gian làm việc <span aria-hidden="true">→</span></a>
                    <a href="#qua-trinh-hoc" class="ec-secondary"><span aria-hidden="true">▶</span> Xem tính năng</a>
                </div>
                <ul class="ec-hero-benefits">
                                            <li><span aria-hidden="true">✓</span>Dễ sử dụng</li>
                                            <li><span aria-hidden="true">✓</span>Bảo mật dữ liệu</li>
                                            <li><span aria-hidden="true">✓</span>Đồng bộ Google Drive</li>
                                            <li><span aria-hidden="true">✓</span>Phù hợp mọi cấp học</li>
                                    </ul>
            </div>
            <div class="ec-hero-art"><img src="/images/home-reference-devices.webp" width="891" height="546" fetchpriority="high" alt="Minh họa EasyConnect trên máy tính và điện thoại: lớp học, tài liệu, bài kiểm tra và kết quả học tập; dữ liệu minh họa." /></div>
        </div>
        <div class="ec-home-container">
            <div class="ec-feature-strip">
                                    <div class="ec-feature"><span class="ec-feature-icon ec-tone-green"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M16 3a4 4 0 0 1 0 8M22 21v-2a4 4 0 0 0-3-3.87M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0" /></svg>
    </span><div><h2>Quản lý lớp học</h2><p>Tổ chức lớp học và học sinh khoa học</p></div></div>
                                    <div class="ec-feature"><span class="ec-feature-icon ec-tone-yellow"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7V5a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z" /></svg>
    </span><div><h2>Chia sẻ tài liệu</h2><p>Cung cấp tài liệu học tập linh hoạt</p></div></div>
                                    <div class="ec-feature"><span class="ec-feature-icon ec-tone-pink"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m16 3 5 5M3 21l5-1L21 7a2 2 0 0 0-5-5L3 15v6Z" /></svg>
    </span><div><h2>Giao bài tập</h2><p>Tạo và giao bài tập nhanh chóng</p></div></div>
                                    <div class="ec-feature"><span class="ec-feature-icon ec-tone-purple"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 5H5v16h14V5h-4M9 3h6v4H9V3Zm-1 11 3 3 5-6" /></svg>
    </span><div><h2>Kiểm tra trực tuyến</h2><p>Tạo đề, chấm điểm tự động</p></div></div>
                                    <div class="ec-feature"><span class="ec-feature-icon ec-tone-blue"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 20V12M12 20V4M19 20V8" /></svg>
    </span><div><h2>Theo dõi kết quả</h2><p>Tổng hợp và phân tích tiến bộ</p></div></div>
                                    <div class="ec-feature"><span class="ec-feature-icon ec-tone-teal"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m8 3 8 0 7 12-4 6H5l-4-6L8 3Zm0 0 7 12H1m22 0H9l-4 6M16 3 9 15" /></svg>
    </span><div><h2>Đồng bộ Google Drive</h2><p>Lưu trữ và chia sẻ dễ dàng</p></div></div>
                            </div>
        </div>
    </section>
    <section class="ec-process-section" id="qua-trinh-hoc">
        <div class="ec-home-container">
            <div class="ec-process-heading"><h2>Một quá trình học tập hoàn chỉnh</h2><span>🚀 &nbsp; Đơn giản · Hiệu quả · Tiết kiệm thời gian</span></div>
            <ol class="ec-process-grid">
                                    <li class="ec-process-card ec-tone-blue"><span class="ec-process-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M16 3a4 4 0 0 1 0 8M22 21v-2a4 4 0 0 0-3-3.87M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0" /></svg>
    </span><div><h3>1. Lớp học</h3><p>Tạo lớp học và quản lý học sinh</p></div></li>
                                    <li class="ec-process-card ec-tone-yellow"><span class="ec-process-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7V5a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z" /></svg>
    </span><div><h3>2. Tài liệu</h3><p>Cung cấp tài liệu học tập</p></div></li>
                                    <li class="ec-process-card ec-tone-pink"><span class="ec-process-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m16 3 5 5M3 21l5-1L21 7a2 2 0 0 0-5-5L3 15v6Z" /></svg>
    </span><div><h3>3. Luyện tập</h3><p>Giao bài tập và thực hành</p></div></li>
                                    <li class="ec-process-card ec-tone-purple"><span class="ec-process-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 5H5v16h14V5h-4M9 3h6v4H9V3Zm-1 11 3 3 5-6" /></svg>
    </span><div><h3>4. Kiểm tra</h3><p>Tạo bài kiểm tra trực tuyến</p></div></li>
                                    <li class="ec-process-card ec-tone-teal"><span class="ec-process-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 20V12M12 20V4M19 20V8" /></svg>
    </span><div><h3>5. Kết quả</h3><p>Tổng hợp và lưu trữ kết quả</p></div></li>
                                    <li class="ec-process-card ec-tone-orange"><span class="ec-process-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m21 21-6-6M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0" /></svg>
    </span><div><h3>6. Phân tích</h3><p>Phân tích điểm mạnh, điểm yếu</p></div></li>
                                    <li class="ec-process-card ec-tone-rose"><span class="ec-process-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12a9 9 0 1 1-9-9M17 12a5 5 0 1 1-5-5m0 5 9-9m-5 0h5v5" /></svg>
    </span><div><h3>7. Cải thiện</h3><p>Đề xuất lộ trình học tập phù hợp</p></div></li>
                            </ol>
        </div>
    </section>
    <div class="ec-home-container ec-ownership">
                    <div class="mb-7 p-3.5 sm:p-4 rounded-2xl bg-white/90 backdrop-blur-sm border border-blue-100 shadow-xs hover:shadow-md transition-shadow">
                        <div class="flex items-start gap-3">
                            <div class="w-8 h-8 sm:w-9 sm:h-9 rounded-xl bg-gradient-to-br from-blue-600 to-indigo-600 text-white flex items-center justify-center shrink-0 shadow-xs mt-0.5">
                                <svg class="w-4 h-4 sm:w-5 sm:h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z"/></svg>
                            </div>
                            <div class="min-w-0">
                                <div class="text-xs sm:text-sm font-extrabold text-slate-900 tracking-tight flex items-center gap-1.5 flex-wrap">
                                    <span>Dữ liệu của bạn – Bạn toàn quyền làm chủ.</span>
                                    <span class="inline-flex items-center gap-1 px-2 py-0.5 rounded-full bg-blue-50 text-blue-700 text-[10px] font-bold border border-blue-200/60">
                                        <svg class="w-2.5 h-2.5 text-blue-600" viewBox="0 0 24 24" fill="currentColor"><path d="M19.35 10.04C18.67 6.59 15.64 4 12 4 9.11 4 6.6 5.64 5.35 8.04 2.34 8.36 0 10.91 0 14c0 3.31 2.69 6 6 6h13c2.76 0 5-2.24 5-5 0-2.64-2.05-4.78-4.65-4.96z"/></svg>
                                        Google Drive
                                    </span>
                                </div>
                                <p class="text-xs text-slate-600 mt-1 leading-relaxed">
                                    EasyConnect giúp bạn chủ động quản lý và lưu giữ dữ liệu của mình thông qua khả năng kết nối, đồng bộ với Google Drive cá nhân.
                                </p>
                            </div>
                        </div>
                    </div>

    </div>

    <section class="py-16 sm:py-24 bg-slate-50/60">
        <div class="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="text-center max-w-2xl mx-auto mb-14">
                <div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-blue-100 text-blue-700 text-xs font-bold uppercase tracking-wider mb-4">
                    MỘT NỀN TẢNG CHO TOÀN BỘ QUÁ TRÌNH HỌC
                </div>
                <h2 class="text-2xl sm:text-3xl font-extrabold text-slate-900 tracking-tight mb-4">
                    Học và kiểm tra trên<br>cùng một hệ thống
                </h2>
                <p class="text-slate-600 text-sm sm:text-base leading-relaxed">
                    Kiểm tra là một phần của quá trình học — không phải công cụ riêng biệt.
                </p>
            </div>

            <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">

                <div class="bg-white rounded-3xl p-6 sm:p-7 border border-blue-100 shadow-sm hover:shadow-lg hover:border-blue-300 transition-all flex flex-col justify-between">
                    <div>
                        <div class="w-12 h-12 rounded-2xl bg-blue-600 text-white flex items-center justify-center text-xl mb-5 shadow-md">
                            📚
                        </div>
                        <h3 class="text-base sm:text-lg font-extrabold text-slate-900 mb-2.5">Quản lý quá trình học</h3>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed mb-5">
                            Tổ chức lớp học, chia sẻ tài liệu, giao bài tập và theo dõi hoạt động học tập của từng lớp.
                        </p>
                        <div class="space-y-2 mb-4">
                                                        <div class="flex items-center gap-2 text-xs text-slate-600">
                                <svg class="w-3.5 h-3.5 text-blue-500 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                                <span>Tài liệu bài học</span>
                            </div>
                                                        <div class="flex items-center gap-2 text-xs text-slate-600">
                                <svg class="w-3.5 h-3.5 text-blue-500 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                                <span>Bài tập</span>
                            </div>
                                                        <div class="flex items-center gap-2 text-xs text-slate-600">
                                <svg class="w-3.5 h-3.5 text-blue-500 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                                <span>Giáo án</span>
                            </div>
                                                        <div class="flex items-center gap-2 text-xs text-slate-600">
                                <svg class="w-3.5 h-3.5 text-blue-500 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                                <span>Video, hình ảnh</span>
                            </div>
                                                    </div>
                    </div>
                    <div class="pt-3 border-t border-slate-100 text-[11px] font-semibold text-blue-600 flex items-center gap-1">
                        <span>Kho học liệu tập trung</span>
                        <span aria-hidden="true">&rarr;</span>
                    </div>
                </div>

                <div class="bg-white rounded-3xl p-6 sm:p-7 border border-indigo-100 shadow-sm hover:shadow-lg hover:border-indigo-300 transition-all flex flex-col justify-between">
                    <div>
                        <div class="w-12 h-12 rounded-2xl bg-indigo-600 text-white flex items-center justify-center text-xl mb-5 shadow-md">
                            📝
                        </div>
                        <h3 class="text-base sm:text-lg font-extrabold text-slate-900 mb-2.5">Kiểm tra trực tuyến</h3>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed mb-4">
                            Tạo bài kiểm tra nhanh chóng từ ngân hàng câu hỏi với đa dạng loại câu hỏi và thiết lập linh hoạt.
                        </p>

                        <div class="p-2.5 rounded-xl bg-slate-50 border border-slate-200 mb-4">
                            <div class="flex items-center justify-between mb-1.5">
                                <span class="text-[9px] font-bold text-slate-500">Câu 1/5</span>
                                <span class="text-[9px] font-bold text-blue-600">1 điểm</span>
                            </div>
                            <div class="text-[11px] font-semibold text-slate-700 mb-1.5">Hình nào là tam giác?</div>
                            <div class="grid grid-cols-2 gap-1">
                                                                <div class="p-1 rounded-md bg-blue-100 border border-blue-500 text-blue-700 font-bold text-center text-xs">
                                    △
                                </div>
                                                                <div class="p-1 rounded-md bg-white border border-slate-200 text-slate-600 text-center text-xs">
                                    ○
                                </div>
                                                                <div class="p-1 rounded-md bg-white border border-slate-200 text-slate-600 text-center text-xs">
                                    □
                                </div>
                                                                <div class="p-1 rounded-md bg-white border border-slate-200 text-slate-600 text-center text-xs">
                                    ▽
                                </div>
                                                            </div>
                        </div>
                    </div>
                    <div class="pt-3 border-t border-slate-100 text-[11px] font-semibold text-indigo-600 flex items-center gap-1">
                        <span>Thi trắc nghiệm bảo mật</span>
                        <span aria-hidden="true">&rarr;</span>
                    </div>
                </div>

                <div class="bg-white rounded-3xl p-6 sm:p-7 border border-emerald-100 shadow-sm hover:shadow-lg hover:border-emerald-300 transition-all flex flex-col justify-between">
                    <div>
                        <div class="w-12 h-12 rounded-2xl bg-emerald-600 text-white flex items-center justify-center text-xl mb-5 shadow-md">
                            📊
                        </div>
                        <h3 class="text-base sm:text-lg font-extrabold text-slate-900 mb-2.5">Theo dõi & phân tích</h3>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed mb-4">
                            Lưu trữ kết quả, theo dõi tiến bộ và phân tích chi tiết để cải thiện chất lượng học tập.
                        </p>

                        <div class="space-y-1.5 mb-4">
                                                        <div>
                                <div class="flex justify-between text-[10px] mb-0.5">
                                    <span class="text-slate-600 font-medium">Số học</span>
                                    <span class="font-bold text-emerald-600">88%</span>
                                </div>
                                <div class="h-1.5 bg-slate-100 rounded-full overflow-hidden">
                                    <div class="h-full bg-emerald-500 rounded-full transition-all" style="width:88%"></div>
                                </div>
                            </div>
                                                        <div>
                                <div class="flex justify-between text-[10px] mb-0.5">
                                    <span class="text-slate-600 font-medium">Phương trình</span>
                                    <span class="font-bold text-blue-600">70%</span>
                                </div>
                                <div class="h-1.5 bg-slate-100 rounded-full overflow-hidden">
                                    <div class="h-full bg-blue-500 rounded-full transition-all" style="width:70%"></div>
                                </div>
                            </div>
                                                        <div>
                                <div class="flex justify-between text-[10px] mb-0.5">
                                    <span class="text-slate-600 font-medium">Hình học</span>
                                    <span class="font-bold text-amber-600">45%</span>
                                </div>
                                <div class="h-1.5 bg-slate-100 rounded-full overflow-hidden">
                                    <div class="h-full bg-amber-500 rounded-full transition-all" style="width:45%"></div>
                                </div>
                            </div>
                                                    </div>
                    </div>
                    <div class="pt-3 border-t border-slate-100 text-[11px] font-semibold text-emerald-600 flex items-center gap-1">
                        <span>Hồ sơ học tập toàn diện</span>
                        <span aria-hidden="true">&rarr;</span>
                    </div>
                </div>

                <div class="bg-white rounded-3xl p-6 sm:p-7 border border-blue-200/90 shadow-sm hover:shadow-lg hover:border-blue-400 transition-all flex flex-col justify-between relative overflow-hidden group">
                    <div class="absolute -right-6 -top-6 w-20 h-20 bg-blue-100/50 rounded-full blur-xl pointer-events-none"></div>
                    <div>
                        <div class="w-12 h-12 rounded-2xl bg-gradient-to-br from-blue-600 to-indigo-600 text-white flex items-center justify-center text-xl mb-5 shadow-md group-hover:scale-105 transition-transform">
                            <svg class="w-6 h-6 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z"/></svg>
                        </div>
                        <div class="flex items-center gap-1.5 mb-1">
                            <h3 class="text-base sm:text-lg font-extrabold text-slate-900">Làm chủ dữ liệu cá nhân</h3>
                        </div>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed mb-4">
                            Chủ động lưu trữ, sao lưu và quản lý dữ liệu với Google Drive của chính bạn.
                        </p>

                        <div class="p-2.5 rounded-xl bg-slate-50 border border-slate-200/80 mb-4 space-y-1.5">
                            <div class="flex items-center justify-between">
                                <span class="text-[10px] font-bold text-slate-700 flex items-center gap-1">
                                    <svg class="w-3.5 h-3.5 text-blue-600 shrink-0" viewBox="0 0 24 24" fill="currentColor"><path d="M19.35 10.04C18.67 6.59 15.64 4 12 4 9.11 4 6.6 5.64 5.35 8.04 2.34 8.36 0 10.91 0 14c0 3.31 2.69 6 6 6h13c2.76 0 5-2.24 5-5 0-2.64-2.05-4.78-4.65-4.96z"/></svg>
                                    Google Drive
                                </span>
                                <span class="px-1.5 py-0.5 rounded-md bg-emerald-100 text-emerald-700 text-[9px] font-bold">Đã đồng bộ</span>
                            </div>
                            <div class="text-[9px] text-slate-500 font-mono bg-white px-2 py-1 rounded border border-slate-200/60 truncate flex items-center gap-1">
                                <span class="text-amber-500">📁</span> EasyConnect / Classes / 7A
                            </div>
                        </div>
                    </div>
                    <div class="pt-3 border-t border-slate-100 text-[11px] font-semibold text-blue-600 flex items-center gap-1">
                        <span>Toàn quyền kiểm soát dữ liệu</span>
                        <span aria-hidden="true">&rarr;</span>
                    </div>
                </div>
            </div>
        </div>
    </section>

    <section class="py-16 sm:py-24 bg-white" id="kiem-tra-truc-tuyen">
        <div class="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="grid lg:grid-cols-2 gap-12 lg:gap-16 items-center">
                <div>
                    <div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-indigo-100 text-indigo-700 text-xs font-bold uppercase tracking-wider mb-5">
                        KIỂM TRA TRỰC TUYẾN TỐI ƯU
                    </div>
                    <h2 class="text-2xl sm:text-3xl font-extrabold text-slate-900 tracking-tight mb-4">
                        Kiểm tra trực tuyến tối ưu cho giáo viên và học sinh
                    </h2>
                    <p class="text-slate-600 text-sm sm:text-base leading-relaxed mb-8">
                        Tạo bài kiểm tra, quản lý ngân hàng câu hỏi, thiết lập linh hoạt và theo dõi kết quả chi tiết.
                    </p>

                    <div class="space-y-5">
                                                                        <div class="flex gap-4">
                            <div class="w-10 h-10 rounded-xl bg-blue-100 text-blue-600 flex items-center justify-center text-lg flex-shrink-0">
                                ⚡
                            </div>
                            <div>
                                <h3 class="font-bold text-slate-900 text-sm mb-1">Tạo bài kiểm tra nhanh</h3>
                                <p class="text-sm text-slate-600 leading-relaxed">Sử dụng ngân hàng câu hỏi, tải sử dụng cho nhiều lớp và nhiều bài kiểm tra.</p>
                            </div>
                        </div>
                                                <div class="flex gap-4">
                            <div class="w-10 h-10 rounded-xl bg-indigo-100 text-indigo-600 flex items-center justify-center text-lg flex-shrink-0">
                                🎯
                            </div>
                            <div>
                                <h3 class="font-bold text-slate-900 text-sm mb-1">Đa dạng dạng câu hỏi</h3>
                                <p class="text-sm text-slate-600 leading-relaxed">Trắc nghiệm, đúng/sai, điền đáp án, ghép nối, câu hỏi ngắn, có hình ảnh/âm thanh.</p>
                            </div>
                        </div>
                                                <div class="flex gap-4">
                            <div class="w-10 h-10 rounded-xl bg-violet-100 text-violet-600 flex items-center justify-center text-lg flex-shrink-0">
                                ⚙️
                            </div>
                            <div>
                                <h3 class="font-bold text-slate-900 text-sm mb-1">Thiết lập linh hoạt</h3>
                                <p class="text-sm text-slate-600 leading-relaxed">Thời gian, số lần làm, trộn câu hỏi, trộn đáp án, chọn câu ngẫu nhiên từ ngân hàng.</p>
                            </div>
                        </div>
                                                <div class="flex gap-4">
                            <div class="w-10 h-10 rounded-xl bg-emerald-100 text-emerald-600 flex items-center justify-center text-lg flex-shrink-0">
                                📱
                            </div>
                            <div>
                                <h3 class="font-bold text-slate-900 text-sm mb-1">Giao diện thân thiện</h3>
                                <p class="text-sm text-slate-600 leading-relaxed">Tối ưu cho điện thoại, tự động lưu bài và hạn chế nộp nhầm.</p>
                            </div>
                        </div>
                                            </div>
                </div>

                <div class="space-y-4">

                    <div class="bg-white rounded-2xl border border-slate-200 shadow-xl overflow-hidden">
                        <div class="bg-blue-600 px-5 py-3 flex items-center justify-between">
                            <div>
                                <div class="text-white font-bold text-sm">Kiểm tra chương 2 · Số học</div>
                                <div class="text-blue-200 text-xs">Lớp Toán 7A · 45 phút</div>
                            </div>
                            <div class="bg-white/20 rounded-xl px-3 py-1.5 text-white font-black text-base tabular-nums">
                                00:34:11
                            </div>
                        </div>
                        <div class="p-5">
                            <div class="flex items-center gap-1 mb-4">
                                                                <div class="w-7 h-7 rounded-lg flex items-center justify-center text-xs font-bold bg-blue-600 text-white">
                                    1
                                </div>
                                                                <div class="w-7 h-7 rounded-lg flex items-center justify-center text-xs font-bold bg-blue-600 text-white">
                                    2
                                </div>
                                                                <div class="w-7 h-7 rounded-lg flex items-center justify-center text-xs font-bold bg-white border-2 border-blue-600 text-blue-600">
                                    3
                                </div>
                                                                <div class="w-7 h-7 rounded-lg flex items-center justify-center text-xs font-bold bg-slate-100 text-slate-400">
                                    4
                                </div>
                                                                <div class="w-7 h-7 rounded-lg flex items-center justify-center text-xs font-bold bg-slate-100 text-slate-400">
                                    5
                                </div>
                                                                <div class="w-7 h-7 rounded-lg flex items-center justify-center text-xs font-bold bg-slate-100 text-slate-400">
                                    6
                                </div>
                                                                <div class="w-7 h-7 rounded-lg flex items-center justify-center text-xs font-bold bg-slate-100 text-slate-400">
                                    7
                                </div>
                                                                <div class="w-7 h-7 rounded-lg flex items-center justify-center text-xs font-bold bg-slate-100 text-slate-400">
                                    8
                                </div>
                                                                <span class="text-xs text-slate-400 ml-1">...</span>
                            </div>
                            <div class="text-sm font-semibold text-slate-800 mb-4 leading-relaxed">
                                Câu 3. Giá trị của biểu thức: 2x + 3khi x = 4 là bao nhiêu?
                            </div>
                            <div class="space-y-2">
                                                                <div class="flex items-center gap-3 p-3 rounded-xl bg-slate-50 border border-slate-200 cursor-pointer">
                                    <div class="w-5 h-5 rounded-full bg-white border-2 border-slate-300 flex items-center justify-center flex-shrink-0">
                                                                            </div>
                                    <span class="text-sm font-medium text-slate-700">A. 8</span>
                                </div>
                                                                <div class="flex items-center gap-3 p-3 rounded-xl bg-blue-50 border-2 border-blue-500 cursor-pointer">
                                    <div class="w-5 h-5 rounded-full bg-blue-600 flex items-center justify-center flex-shrink-0">
                                        <svg class="w-3 h-3 text-white" fill="currentColor" viewBox="0 0 20 20"><circle cx="10" cy="10" r="5"/></svg>                                    </div>
                                    <span class="text-sm font-medium text-blue-700 font-semibold">B. 11</span>
                                </div>
                                                                <div class="flex items-center gap-3 p-3 rounded-xl bg-slate-50 border border-slate-200 cursor-pointer">
                                    <div class="w-5 h-5 rounded-full bg-white border-2 border-slate-300 flex items-center justify-center flex-shrink-0">
                                                                            </div>
                                    <span class="text-sm font-medium text-slate-700">C. 9</span>
                                </div>
                                                                <div class="flex items-center gap-3 p-3 rounded-xl bg-slate-50 border border-slate-200 cursor-pointer">
                                    <div class="w-5 h-5 rounded-full bg-white border-2 border-slate-300 flex items-center justify-center flex-shrink-0">
                                                                            </div>
                                    <span class="text-sm font-medium text-slate-700">D. 10</span>
                                </div>
                                                            </div>
                            <div class="flex items-center justify-between mt-4">
                                <span class="px-4 py-2 rounded-xl bg-slate-100 text-slate-600 text-sm font-semibold hover:bg-slate-200 transition-colors">← Câu trước</span>
                                <span class="px-4 py-2 rounded-xl bg-blue-600 text-white text-sm font-semibold hover:bg-blue-700 transition-colors">Câu tiếp →</span>
                            </div>
                        </div>
                    </div>

                    <div class="bg-white rounded-2xl border border-slate-200 shadow-md p-4">
                        <div class="text-xs font-bold text-slate-500 uppercase mb-3">Danh sách bài kiểm tra</div>
                        <div class="space-y-2">
                                                        <div class="flex items-center justify-between p-2.5 rounded-xl bg-slate-50 border border-slate-100">
                                <div>
                                    <div class="text-xs font-bold text-slate-800">Kiểm tra giữa kỳ</div>
                                    <div class="text-[10px] text-slate-500">Lớp 7A · 49 phút</div>
                                </div>
                                <span class="px-2.5 py-1 rounded-lg text-[10px] font-bold
                                    bg-blue-100 text-blue-700">
                                    Làm bài
                                </span>
                            </div>
                                                        <div class="flex items-center justify-between p-2.5 rounded-xl bg-slate-50 border border-slate-100">
                                <div>
                                    <div class="text-xs font-bold text-slate-800">Kiểm tra giữa kỳ</div>
                                    <div class="text-[10px] text-slate-500">Lớp 7A · 49 phút</div>
                                </div>
                                <span class="px-2.5 py-1 rounded-lg text-[10px] font-bold
                                    bg-amber-100 text-amber-700">
                                    Chờ nộp
                                </span>
                            </div>
                                                        <div class="flex items-center justify-between p-2.5 rounded-xl bg-slate-50 border border-slate-100">
                                <div>
                                    <div class="text-xs font-bold text-slate-800">Bài luyện tập 2</div>
                                    <div class="text-[10px] text-slate-500">Lớp 7A · 30 phút</div>
                                </div>
                                <span class="px-2.5 py-1 rounded-lg text-[10px] font-bold
                                    bg-slate-100 text-slate-500">
                                    Đã làm
                                </span>
                            </div>
                                                    </div>
                    </div>
                </div>
            </div>
        </div>
    </section>

    <section class="py-16 sm:py-24 bg-gradient-to-br from-slate-900 via-slate-800 to-indigo-950 text-white">
        <div class="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="text-center max-w-3xl mx-auto mb-14">
                <div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-slate-800 border border-slate-700 text-blue-400 text-xs font-bold uppercase tracking-wider mb-4">
                    VÒNG HỌC TẬP KHÉP KÍN
                </div>
                <h2 class="text-xl sm:text-3xl font-extrabold tracking-tight mb-4">
                    Học → Luyện tập → Kiểm tra<br>
                    <span class="text-blue-400">→ Phân tích → Cải thiện</span>
                </h2>
                <p class="text-slate-300 text-sm sm:text-base leading-relaxed">
                    Quá trình này tiếp tục qua từng bài học và giúp hình thành hồ sơ học tập theo thời gian của mỗi học sinh.
                </p>
            </div>

            <div class="grid grid-cols-1 sm:grid-cols-5 gap-4">
                                                <div class="p-5 rounded-2xl bg-slate-800/80 border border-slate-700/80 text-center hover:border-blue-500/50 transition-all">
                    <div class="text-3xl font-black text-blue-400 mb-2 leading-none">01</div>
                    <div class="text-white font-bold text-sm mb-2">Học</div>
                    <p class="text-slate-400 text-xs leading-relaxed">Giáo viên tổ chức nội dung và cung cấp tài liệu cho lớp.</p>
                </div>
                                <div class="p-5 rounded-2xl bg-slate-800/80 border border-slate-700/80 text-center hover:border-indigo-500/50 transition-all">
                    <div class="text-3xl font-black text-indigo-400 mb-2 leading-none">02</div>
                    <div class="text-white font-bold text-sm mb-2">Luyện tập</div>
                    <p class="text-slate-400 text-xs leading-relaxed">Học sinh xem tài liệu, thực hiện hoạt động học tập và ôn luyện.</p>
                </div>
                                <div class="p-5 rounded-2xl bg-slate-800/80 border border-slate-700/80 text-center hover:border-violet-500/50 transition-all">
                    <div class="text-3xl font-black text-violet-400 mb-2 leading-none">03</div>
                    <div class="text-white font-bold text-sm mb-2">Kiểm tra</div>
                    <p class="text-slate-400 text-xs leading-relaxed">Giáo viên tạo bài kiểm tra từ ngân hàng câu hỏi và giao cho lớp.</p>
                </div>
                                <div class="p-5 rounded-2xl bg-slate-800/80 border border-slate-700/80 text-center hover:border-amber-500/50 transition-all">
                    <div class="text-3xl font-black text-amber-400 mb-2 leading-none">04</div>
                    <div class="text-white font-bold text-sm mb-2">Phân tích</div>
                    <p class="text-slate-400 text-xs leading-relaxed">Kết quả được tổng hợp để xác định nội dung đã nắm hoặc còn yếu.</p>
                </div>
                                <div class="p-5 rounded-2xl bg-slate-800/80 border border-slate-700/80 text-center hover:border-emerald-500/50 transition-all">
                    <div class="text-3xl font-black text-emerald-400 mb-2 leading-none">05</div>
                    <div class="text-white font-bold text-sm mb-2">Cải thiện</div>
                    <p class="text-slate-400 text-xs leading-relaxed">Giáo viên điều chỉnh nội dung, giao thêm bài tập phù hợp.</p>
                </div>
                            </div>
        </div>
    </section>

    <section class="py-16 sm:py-24 bg-white" id="danh-cho-giao-vien">
        <div class="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="text-center max-w-2xl mx-auto mb-14">
                <h2 class="text-2xl sm:text-3xl font-extrabold text-slate-900 tracking-tight mb-3">
                    Được thiết kế cho tất cả
                </h2>
                <p class="text-slate-600 text-sm sm:text-base leading-relaxed">
                    Một nền tảng phục vụ cả giáo viên lẫn học sinh — mỗi bên có không gian phù hợp với vai trò của mình.
                </p>
            </div>

            <div class="grid md:grid-cols-2 gap-8">

                <div class="bg-gradient-to-br from-blue-50 to-indigo-50/60 rounded-3xl p-8 border border-blue-100">
                    <div class="flex items-center gap-4 mb-6">
                        <div class="w-14 h-14 rounded-2xl bg-blue-600 text-white flex items-center justify-center text-2xl shadow-md flex-shrink-0">
                            👩‍🏫
                        </div>
                        <div>
                            <div class="text-xs font-bold text-blue-600 uppercase tracking-wider mb-1">Dành cho giáo viên</div>
                            <h3 class="text-base font-extrabold text-slate-900">Giảm công việc quản lý – Tập trung vào chuyên môn</h3>
                        </div>
                    </div>
                    <div class="space-y-3 mb-6">
                                                <div class="flex items-center gap-3 text-sm text-slate-700">
                            <svg class="w-4 h-4 text-blue-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Quản lý lớp và học sinh</span>
                        </div>
                                                <div class="flex items-center gap-3 text-sm text-slate-700">
                            <svg class="w-4 h-4 text-blue-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Chia sẻ tài liệu, giao bài tập</span>
                        </div>
                                                <div class="flex items-center gap-3 text-sm text-slate-700">
                            <svg class="w-4 h-4 text-blue-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Tạo và chấm bài kiểm tra trực tuyến</span>
                        </div>
                                                <div class="flex items-center gap-3 text-sm text-slate-700">
                            <svg class="w-4 h-4 text-blue-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Theo dõi kết quả và phân tích tiến bộ</span>
                        </div>
                                                <div class="flex items-center gap-3 text-sm text-slate-700">
                            <svg class="w-4 h-4 text-blue-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Đồng bộ dữ liệu với Google Drive cá nhân</span>
                        </div>
                                                <div class="flex items-center gap-3 text-sm text-slate-700">
                            <svg class="w-4 h-4 text-blue-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Chủ động sao lưu và làm chủ dữ liệu</span>
                        </div>
                                                <div class="flex items-center gap-3 text-sm text-slate-700">
                            <svg class="w-4 h-4 text-blue-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Tiết kiệm thời gian, hiệu quả hơn</span>
                        </div>
                                            </div>
                    <div class="p-4 rounded-2xl bg-white border border-blue-200/60 text-sm text-slate-700 font-medium italic mb-4">
                        "Một lớp học. Một hệ thống. Một quá trình học tập xuyên suốt."
                    </div>
                    <RouterLink to="/huong-dan/giao-vien" class="inline-flex items-center gap-2 text-xs sm:text-sm font-bold text-blue-700 hover:text-blue-800 hover:underline">
                        <span>Xem hướng dẫn chi tiết dành cho giáo viên</span>
                        <span aria-hidden="true">&rarr;</span>
                    </RouterLink>
                </div>

                <div class="bg-gradient-to-br from-indigo-50 to-violet-50/60 rounded-3xl p-8 border border-indigo-100" id="danh-cho-hoc-sinh">
                    <div class="flex items-center gap-4 mb-6">
                        <div class="w-14 h-14 rounded-2xl bg-indigo-600 text-white flex items-center justify-center text-2xl shadow-md flex-shrink-0">
                            👨‍🎓
                        </div>
                        <div>
                            <div class="text-xs font-bold text-indigo-600 uppercase tracking-wider mb-1">Dành cho học sinh</div>
                            <h3 class="text-base font-extrabold text-slate-900">Biết mình đang học gì và tiến bộ như thế nào</h3>
                        </div>
                    </div>
                    <div class="space-y-3 mb-6">
                                                <div class="flex items-center gap-3 text-sm text-slate-700">
                            <svg class="w-4 h-4 text-indigo-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Xem nội dung và tài liệu của lớp</span>
                        </div>
                                                <div class="flex items-center gap-3 text-sm text-slate-700">
                            <svg class="w-4 h-4 text-indigo-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Làm bài kiểm tra trực tuyến</span>
                        </div>
                                                <div class="flex items-center gap-3 text-sm text-slate-700">
                            <svg class="w-4 h-4 text-indigo-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Xem kết quả và lịch sử học tập</span>
                        </div>
                                                <div class="flex items-center gap-3 text-sm text-slate-700">
                            <svg class="w-4 h-4 text-indigo-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Nhận nhận xét từ giáo viên</span>
                        </div>
                                                <div class="flex items-center gap-3 text-sm text-slate-700">
                            <svg class="w-4 h-4 text-indigo-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Theo dõi sự tiến bộ của bản thân</span>
                        </div>
                                            </div>
                    <div class="p-4 rounded-2xl bg-white border border-indigo-200/60 text-sm text-slate-700 font-medium italic mb-4">
                        "Học sinh không chỉ nhìn thấy một điểm số, mà có thể nhìn lại cả quá trình học tập của mình."
                    </div>
                    <RouterLink to="/hoc-sinh" class="inline-flex items-center gap-2 text-xs sm:text-sm font-bold text-indigo-700 hover:text-indigo-800 hover:underline">
                        <span>Khám phá không gian học sinh</span>
                        <span aria-hidden="true">&rarr;</span>
                    </RouterLink>
                </div>
            </div>
        </div>
    </section>

    <section class="py-16 sm:py-24 bg-slate-50/60">
        <div class="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="grid md:grid-cols-2 gap-8">

                <div class="bg-white rounded-3xl p-7 border border-slate-200 shadow-sm">
                    <div class="w-12 h-12 rounded-2xl bg-emerald-100 text-emerald-700 flex items-center justify-center text-2xl mb-5">
                        📱
                    </div>
                    <h3 class="text-xl font-extrabold text-slate-900 mb-3">Tối ưu cho kiểm tra trên điện thoại</h3>
                    <p class="text-sm text-slate-600 leading-relaxed mb-6">
                        EasyConnect được thiết kế theo hướng <strong class="text-slate-800">mobile-first</strong>, giúp học sinh có thể thực hiện bài kiểm tra ngay trên điện thoại, máy tính bảng hoặc máy tính.
                    </p>
                    <div class="grid grid-cols-2 gap-2">
                                                <div class="flex items-center gap-2 text-xs text-slate-700 p-2.5 rounded-xl bg-emerald-50 border border-emerald-100">
                            <svg class="w-3.5 h-3.5 text-emerald-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span class="font-medium">Câu hỏi rõ ràng</span>
                        </div>
                                                <div class="flex items-center gap-2 text-xs text-slate-700 p-2.5 rounded-xl bg-emerald-50 border border-emerald-100">
                            <svg class="w-3.5 h-3.5 text-emerald-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span class="font-medium">Chữ dễ đọc</span>
                        </div>
                                                <div class="flex items-center gap-2 text-xs text-slate-700 p-2.5 rounded-xl bg-emerald-50 border border-emerald-100">
                            <svg class="w-3.5 h-3.5 text-emerald-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span class="font-medium">Thao tác ít</span>
                        </div>
                                                <div class="flex items-center gap-2 text-xs text-slate-700 p-2.5 rounded-xl bg-emerald-50 border border-emerald-100">
                            <svg class="w-3.5 h-3.5 text-emerald-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span class="font-medium">Tự động lưu bài</span>
                        </div>
                                                <div class="flex items-center gap-2 text-xs text-slate-700 p-2.5 rounded-xl bg-emerald-50 border border-emerald-100">
                            <svg class="w-3.5 h-3.5 text-emerald-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span class="font-medium">Điều hướng nhanh</span>
                        </div>
                                                <div class="flex items-center gap-2 text-xs text-slate-700 p-2.5 rounded-xl bg-emerald-50 border border-emerald-100">
                            <svg class="w-3.5 h-3.5 text-emerald-600 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span class="font-medium">Hạn chế nộp nhầm</span>
                        </div>
                                            </div>
                </div>

                <div class="bg-white rounded-3xl p-7 border border-slate-200 shadow-sm">
                    <div class="w-12 h-12 rounded-2xl bg-violet-100 text-violet-700 flex items-center justify-center text-2xl mb-5">
                        🤖
                    </div>
                    <h3 class="text-xl font-extrabold text-slate-900 mb-3">AI hỗ trợ giáo viên</h3>
                    <p class="text-sm text-slate-600 leading-relaxed mb-6">
                        EasyConnect từng bước ứng dụng AI vào các công việc phù hợp — <strong class="text-slate-800">AI hỗ trợ giáo viên ra quyết định, giáo viên vẫn là người kiểm soát cuối cùng.</strong>
                    </p>
                    <div class="space-y-3">
                                                <div class="flex items-center gap-3 p-3 rounded-xl bg-violet-50 border border-violet-100">
                            <span class="text-base">🎯</span>
                            <span class="text-xs text-slate-700 font-medium">Gợi ý câu hỏi từ nội dung bài học</span>
                        </div>
                                                <div class="flex items-center gap-3 p-3 rounded-xl bg-violet-50 border border-violet-100">
                            <span class="text-base">📊</span>
                            <span class="text-xs text-slate-700 font-medium">Phân tích kết quả &amp; phát hiện điểm yếu</span>
                        </div>
                                                <div class="flex items-center gap-3 p-3 rounded-xl bg-violet-50 border border-violet-100">
                            <span class="text-base">💬</span>
                            <span class="text-xs text-slate-700 font-medium">Gợi ý nhận xét học tập cá nhân hóa</span>
                        </div>
                                                <div class="flex items-center gap-3 p-3 rounded-xl bg-violet-50 border border-violet-100">
                            <span class="text-base">📋</span>
                            <span class="text-xs text-slate-700 font-medium">Gợi ý bài kiểm tra theo mức độ</span>
                        </div>
                                            </div>
                </div>
            </div>
        </div>
    </section>

    <section class="py-16 sm:py-24 bg-white">
        <div class="max-w-5xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="bg-gradient-to-br from-slate-900 via-slate-800 to-indigo-950 rounded-3xl p-8 sm:p-14 text-white text-center shadow-2xl relative overflow-hidden">
                <div class="absolute -right-16 -top-16 w-72 h-72 bg-blue-500/10 rounded-full blur-3xl pointer-events-none"></div>
                <div class="absolute -left-16 -bottom-16 w-72 h-72 bg-indigo-500/10 rounded-full blur-3xl pointer-events-none"></div>

                <div class="relative z-10 max-w-3xl mx-auto">
                    <div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-slate-800 border border-slate-700 text-blue-400 text-xs font-bold uppercase tracking-wider mb-6">
                        KẾT QUẢ HỌC TẬP CÓ Ý NGHĨA HƠN ĐIỂM SỐ
                    </div>
                    <h2 class="text-xl sm:text-2xl font-extrabold tracking-tight mb-5">
                        Thay vì chỉ hiển thị<br>
                        <span class="text-4xl sm:text-5xl font-black text-blue-400 block mt-2">8,0 điểm</span>
                    </h2>
                    <p class="text-slate-300 text-sm sm:text-base leading-relaxed mb-8">
                        EasyConnect giúp giáo viên biết chính xác hơn:
                    </p>
                    <div class="grid sm:grid-cols-2 gap-4 text-left">
                                                <div class="flex items-center gap-3 p-4 rounded-2xl bg-slate-800/80 border border-slate-700">
                            <span class="text-xl">✅</span>
                            <span class="text-sm text-slate-200 font-medium">Học sinh làm tốt nội dung nào</span>
                        </div>
                                                <div class="flex items-center gap-3 p-4 rounded-2xl bg-slate-800/80 border border-slate-700">
                            <span class="text-xl">❌</span>
                            <span class="text-sm text-slate-200 font-medium">Sai nhiều ở nội dung nào</span>
                        </div>
                                                <div class="flex items-center gap-3 p-4 rounded-2xl bg-slate-800/80 border border-slate-700">
                            <span class="text-xl">⚠️</span>
                            <span class="text-sm text-slate-200 font-medium">Nội dung nào cả lớp đang gặp khó khăn</span>
                        </div>
                                                <div class="flex items-center gap-3 p-4 rounded-2xl bg-slate-800/80 border border-slate-700">
                            <span class="text-xl">🔄</span>
                            <span class="text-sm text-slate-200 font-medium">Nội dung nào cần ôn tập lại</span>
                        </div>
                                            </div>
                    <p class="text-slate-400 text-sm mt-8">
                        Từ đó, kiểm tra không còn chỉ để lấy điểm mà trở thành một phần của quá trình cải thiện chất lượng học tập.
                    </p>
                </div>
            </div>
        </div>
    </section>

    <section class="py-16 sm:py-24 bg-white" id="faq">
        <div class="max-w-3xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="text-center mb-12">
                <div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-slate-100 text-slate-600 text-xs font-bold uppercase tracking-wider mb-4">
                    HỎI ĐÁP THƯỜNG GẶP
                </div>
                <h2 class="text-2xl sm:text-3xl font-extrabold text-slate-900 tracking-tight">
                    Bạn có thắc mắc gì không?
                </h2>
            </div>

            <FaqAccordion :items="homeFaqs" group="home-faq" />

            <div class="text-center mt-8">
                <RouterLink to="/faq" class="text-blue-600 text-sm font-semibold hover:underline inline-flex items-center gap-1">
                    Xem tất cả câu hỏi thường gặp
                    <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M14 5l7 7m0 0l-7 7m7-7H3"/></svg>
                </RouterLink>
            </div>
        </div>
    </section>

    <section class="py-16 sm:py-24 bg-slate-50/60">
        <div class="max-w-5xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="bg-gradient-to-r from-blue-600 via-indigo-600 to-blue-700 rounded-3xl p-8 sm:p-14 text-white text-center shadow-xl relative overflow-hidden">
                <div class="absolute -right-16 -top-16 w-72 h-72 bg-white/10 rounded-full blur-2xl pointer-events-none"></div>
                <div class="absolute -left-16 -bottom-16 w-72 h-72 bg-indigo-300/10 rounded-full blur-2xl pointer-events-none"></div>

                <div class="relative z-10 max-w-3xl mx-auto">
                    <div class="text-base sm:text-lg font-black tracking-wide text-white mb-1">EasyConnect</div>
                    <div class="text-[11px] sm:text-xs font-semibold text-blue-200 uppercase tracking-widest mb-5">Nền tảng quản lý lớp học</div>

                    <h2 class="text-xl sm:text-3xl font-extrabold mb-4 tracking-tight leading-snug">
                        Tổ chức lớp học. Chia sẻ tài liệu.<br>
                        Kiểm tra trực tuyến. Theo dõi kết quả.
                    </h2>
                    <p class="text-blue-100 text-sm sm:text-base leading-relaxed mb-8 max-w-xl mx-auto">
                        Tất cả trên một nền tảng được thiết kế cho giáo viên và học sinh.
                    </p>

                    <div class="flex flex-wrap items-center justify-center gap-4">
                                                    <RouterLink to="/login" class="px-8 py-4 rounded-2xl bg-white text-blue-700 font-extrabold hover:bg-blue-50 transition-all shadow-lg hover:scale-105 flex items-center gap-2">
                                <span>Bắt đầu với EasyConnect</span>
                                <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M14 5l7 7m0 0l-7 7m7-7H3"/></svg>
                            </RouterLink>
                                                <RouterLink to="/pricing" class="px-7 py-4 rounded-2xl bg-blue-800/80 hover:bg-blue-800 text-white font-bold transition-all border border-blue-400/40">
                            Xem Bảng giá →
                        </RouterLink>
                    </div>
                </div>
            </div>
        </div>
    </section>

    </main>
    <HomeFooter />
  </div>
</template>
