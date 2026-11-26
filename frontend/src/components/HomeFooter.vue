<script setup lang="ts">
import '../assets/home-footer.css'

function scrollToTop() {
  const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  window.scrollTo({ top: 0, behavior: reduceMotion ? 'instant' : 'smooth' })
}
</script>

<template>
  <footer class="ec-footer">
  <div class="ec-footer-container">
      <div class="ec-footer-grid">
          <div class="ec-footer-brand">
              <RouterLink class="ec-footer-logo" to="/" aria-label="EasyConnect — Trang chủ">
                  <img src="/images/logo-ui.webp" alt="" width="535" height="400" loading="lazy">
                  <span><span class="ec-footer-easy">Easy</span><span class="ec-footer-connect">Connect</span></span>
              </RouterLink>
              <p>EasyConnect hỗ trợ giáo viên quản lý lớp học, giao bài tập, tổ chức kiểm tra và theo dõi kết quả học tập trên một nền tảng trực tuyến.</p>
              <p class="ec-footer-tagline">Đơn giản, trực quan và thuận tiện trên mọi thiết bị.</p>
          </div>
                          <nav aria-label="Tính năng">
                  <h2>Tính năng</h2>
                  <ul>
                                                  <li>
                              <RouterLink to="/huong-dan/giao-vien/giao-va-cham-bai-tap" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M7 3h10a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Zm2 5h6M9 12h6M9 16h4" /></svg>
                                  <span>Bài tập</span>
                                                                  </RouterLink>
                          </li>
                                                  <li>
                              <RouterLink to="/huong-dan/giao-vien/de-thi-va-khao-thi" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M7 3h10a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Zm2 5h6M9 12h6M9 16h4" /></svg>
                                  <span>Đề kiểm tra</span>
                                                                  </RouterLink>
                          </li>
                                                  <li>
                              <RouterLink to="/ket-qua-hoc-tap" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M3 12h4v9H3v-9Zm7-8h4v17h-4V4Zm7 4h4v13h-4V8Z" /></svg>
                                  <span>Kết quả học tập</span>
                                                                  </RouterLink>
                          </li>
                                                  <li>
                              <RouterLink to="/huong-dan/giao-vien/kho-hoc-lieu" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M12 5v16M12 5C8 2 4 3 2 4v15c3-1 6-1 10 2 4-3 7-3 10-2V4c-2-1-6-2-10 1Z" /></svg>
                                  <span>Tài liệu học tập</span>
                                                                  </RouterLink>
                          </li>
                                                  <li>
                              <RouterLink to="/tinh-nang" class="ec-footer-feature">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M3 3h6v6H3V3Zm12 0h6v6h-6V3ZM3 15h6v6H3v-6Zm12 0h6v6h-6v-6Z" /></svg>
                                  <span>Tổng quan tính năng</span>
                                   <span aria-hidden="true">›</span>                                 </RouterLink>
                          </li>
                                          </ul>
              </nav>
                          <nav aria-label="Dành cho học sinh">
                  <h2>Dành cho học sinh</h2>
                  <ul>
                                                  <li>
                              <RouterLink to="/hoc-sinh" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="m2 8 10-5 10 5-10 5L2 8Zm4 2v7c4 3 8 3 12 0v-7m4-2v8" /></svg>
                                  <span>Cổng học sinh EasyConnect</span>
                                                                  </RouterLink>
                          </li>
                                                  <li>
                              <RouterLink to="/huong-dan/hoc-sinh/lam-bai-kiem-tra" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="m16 3 5 5M3 21l5-1L21 7a2 2 0 0 0-5-5L3 15v6Z" /></svg>
                                  <span>Làm bài thi trực tuyến</span>
                                                                  </RouterLink>
                          </li>
                                                  <li>
                              <RouterLink to="/huong-dan/hoc-sinh/nop-bai-tap" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M7 3h10a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Zm2 5h6M9 12h6M9 16h4" /></svg>
                                  <span>Nộp bài tập về nhà</span>
                                                                  </RouterLink>
                          </li>
                                                  <li>
                              <RouterLink to="/huong-dan/hoc-sinh/khong-gian-lop-hoc" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M12 5v16M12 5C8 2 4 3 2 4v15c3-1 6-1 10 2 4-3 7-3 10-2V4c-2-1-6-2-10 1Z" /></svg>
                                  <span>Tài liệu và lớp học</span>
                                                                  </RouterLink>
                          </li>
                                          </ul>
              </nav>
                          <nav aria-label="Dành cho giáo viên">
                  <h2>Dành cho giáo viên</h2>
                  <ul>
                                                  <li>
                              <RouterLink to="/huong-dan/giao-vien" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0M19 8v8m-4-4h8" /></svg>
                                  <span>Hướng dẫn giáo viên</span>
                                                                  </RouterLink>
                          </li>
                                                  <li>
                              <RouterLink to="/huong-dan/giao-vien/giao-va-cham-bai-tap" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M7 3h10a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Zm2 5h6M9 12h6M9 16h4" /></svg>
                                  <span>Giao bài tập cho học sinh</span>
                                                                  </RouterLink>
                          </li>
                                                  <li>
                              <RouterLink to="/huong-dan/giao-vien/de-thi-va-khao-thi" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M7 3h10a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Zm2 5h6M9 12h6M9 16h4" /></svg>
                                  <span>Tạo đề kiểm tra</span>
                                                                  </RouterLink>
                          </li>
                                                  <li>
                              <RouterLink to="/huong-dan/giao-vien/kho-hoc-lieu" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M3 3h6v6H3V3Zm12 0h6v6h-6V3ZM3 15h6v6H3v-6Zm12 0h6v6h-6v-6Z" /></svg>
                                  <span>Quản lý kho học liệu</span>
                                                                  </RouterLink>
                          </li>
                                          </ul>
              </nav>
                          <nav aria-label="Hỗ trợ &amp; pháp lý">
                  <h2>Hỗ trợ &amp; pháp lý</h2>
                  <ul>
                                                  <li>
                              <RouterLink to="/huong-dan-cai-dat" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M12 18h.01M7 2h10a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2Z" /></svg>
                                  <span>Cài EasyConnect lên điện thoại</span>
                                                                  </RouterLink>
                          </li>
                                                  <li>
                              <RouterLink to="/huong-dan" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M12 17h.01M9.5 9a2.5 2.5 0 1 1 4.5 1.5c-1 1-2 1-2 3M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0" /></svg>
                                  <span>Hướng dẫn sử dụng</span>
                                                                  </RouterLink>
                          </li>
                                                  <li>
                              <RouterLink to="/faq" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M7 3h10a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Zm2 5h6M9 12h6M9 16h4" /></svg>
                                  <span>Câu hỏi thường gặp</span>
                                                                  </RouterLink>
                          </li>
                                                  <li>
                              <RouterLink to="/privacy-policy" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M12 3 3 7v5c0 5 4 8 9 10 5-2 9-5 9-10V7l-9-4Z" /></svg>
                                  <span>Chính sách bảo mật</span>
                                                                  </RouterLink>
                          </li>
                                                  <li>
                              <RouterLink to="/terms-of-service" class="">
                                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="M7 3h10a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Zm2 5h6M9 12h6M9 16h4" /></svg>
                                  <span>Điều khoản dịch vụ</span>
                                                                  </RouterLink>
                          </li>
                                          </ul>
              </nav>
                  </div>
      <div class="ec-footer-bottom">
          <p>© {{ new Date().getFullYear() }} EasyConnect Platform</p>
          <button type="button" @click="scrollToTop">
              Lên đầu trang <span aria-hidden="true">↑</span>
          </button>
      </div>
      <nav class="ec-footer-utility" aria-label="Thông tin bổ sung">
          <RouterLink to="/gioi-thieu">Về EasyConnect</RouterLink>
          <RouterLink to="/pricing">Bảng giá dịch vụ</RouterLink>
          <RouterLink to="/huong-dan-cai-dat">Cài EasyConnect lên điện thoại</RouterLink>
          <RouterLink to="/bao-mat">An toàn & bảo mật</RouterLink>
          <RouterLink to="/support">Trung tâm hỗ trợ</RouterLink>
          <RouterLink to="/data-deletion">Xóa dữ liệu</RouterLink>

          <a href="/llms.txt">llms.txt</a>
      </nav>
  </div>
  </footer>
</template>
