export interface GuideStep {
  number: number
  title: string
  action: string
  image: string
  caption: string
  viewport: string
}

export interface GuideArticle {
  slug: string
  role: 'giao-vien' | 'hoc-sinh'
  roleLabel: string
  badge: string
  title: string
  description: string
  steps: GuideStep[]
}

export const CORE_FEATURES = [
  {
    id: 1,
    title: 'Quản lý Lớp học & Lịch dạy',
    description: 'Khởi tạo lớp học với mã tham gia 6 ký tự duy nhất, link mời QR riêng, phê duyệt ghi danh và lịch học hàng tuần.'
  },
  {
    id: 2,
    title: 'Bài tập & Kiểm tra tự luận nộp file',
    description: 'Giao bài theo cả lớp hoặc từng học sinh, hạn nộp kiểm soát từ máy chủ, chấm nháp/công bố và thu hồi bài chưa chấm.'
  },
  {
    id: 3,
    title: 'Khảo thí trực tuyến chống gian lận',
    description: 'Đóng băng snapshot đề thi bất biến lúc bắt đầu, đồng hồ máy chủ Authoritative Timer và tự động lưu đáp án an toàn.'
  },
  {
    id: 4,
    title: 'Bảng điểm & Kết quả học tập',
    description: 'Tổng hợp điểm kiểm tra và bài tập theo lớp, xuất bảng điểm phân trang và cho phép điều chỉnh điểm có nhật ký kiểm toán.'
  },
  {
    id: 5,
    title: 'Kho Học liệu & Google Drive cá nhân',
    description: 'Xuất bản bài giảng, tài liệu PDF/Word/Media dùng chung nhiều lớp, phát trực tuyến HTTP Range và đồng bộ Drive cá nhân.'
  },
  {
    id: 6,
    title: 'Lộ trình học tập phân cấp',
    description: 'Xây dựng chặng lộ trình, mục nhỏ, phân công học sinh và lưu lịch sử đánh giá tiến độ cá nhân bất biến.'
  },
  {
    id: 7,
    title: 'Bảng tin lớp học & Nhận xét',
    description: 'Trao đổi thông báo ghim trên bảng tin lớp học kèm tệp đính kèm và ghi nhận xét định kỳ cho từng học sinh.'
  },
  {
    id: 8,
    title: 'Ngân hàng câu hỏi & Nhập đề thông minh',
    description: 'Hỗ trợ câu đơn, nhóm đoạn văn (Passage/Cloze [[n]]), đa phương tiện và nhập đề Word/Excel có xác nhận đáp án.'
  }
]

export const STANDALONE_FAQS = [
  {
    q: 'EasyConnect là gì?',
    a: 'EasyConnect là nền tảng quản lý lớp học, học liệu, bài tập và kiểm tra trực tuyến độc lập dành cho giáo viên và học sinh.'
  },
  {
    q: 'EasyConnect hoạt động hoàn toàn độc lập không?',
    a: 'Có. Giáo viên và học sinh đăng ký tài khoản, tạo lớp, tải tài liệu lên Google Drive cá nhân, giao bài tập và tổ chức thi trắc nghiệm trực tuyến độc lập 100%.'
  },
  {
    q: 'Kỳ thi trực tuyến chống gian lận bằng cách nào?',
    a: 'Hệ thống sử dụng Snapshot đề thi bất biến lúc bắt đầu thi, đồng hồ máy chủ (Authoritative Server Timer) và loại bỏ hoàn toàn đáp án đúng khỏi API trong khi thí sinh đang làm bài.'
  },
  {
    q: 'Google Drive cá nhân của giáo viên được kết nối như thế nào?',
    a: 'Giáo viên kết nối trực tiếp tài khoản Google Drive của mình thông qua OAuth 2.0 để lưu trữ bài giảng, đề thi và tài liệu lớp học theo thư mục lớp riêng biệt.'
  },
  {
    q: 'Làm thế nào để học sinh tham gia lớp học?',
    a: 'Học sinh đăng nhập vào EasyConnect, nhập mã lớp 6 ký tự hoặc mở trực tiếp đường link mời /j/{token} do giáo viên chia sẻ.'
  }
]

export const GUIDE_ARTICLES: GuideArticle[] = [
  {
    slug: 'bat-dau',
    role: 'giao-vien',
    roleLabel: 'Giáo viên',
    badge: 'Cơ bản',
    title: 'Bắt đầu sử dụng & Đăng nhập cho Giáo viên',
    description: 'Hướng dẫn truy cập hệ thống, đăng nhập an toàn bằng tài khoản giáo viên và làm quen với Dashboard tổng quan.',
    steps: [
      {
        number: 1,
        title: 'Truy cập trang Đăng nhập',
        action: 'Nhập tên đăng nhập/email và mật khẩu tài khoản giáo viên, sau đó nhấn nút "Đăng nhập".',
        image: '/images/guides/teacher/teacher-01-login-desktop.webp',
        caption: 'Giao diện đăng nhập hệ thống EasyConnect dành cho Giáo viên',
        viewport: 'Desktop'
      },
      {
        number: 2,
        title: 'Khám phá Dashboard Giáo viên',
        action: 'Quan sát thanh điều hướng chính gồm Lớp học, Học liệu, Bài tập, Ngân hàng câu hỏi và Đề kiểm tra.',
        image: '/images/guides/teacher/teacher-02-dashboard-desktop.webp',
        caption: 'Bảng điều khiển tổng quan (Dashboard) với đầy đủ lối tắt',
        viewport: 'Desktop'
      },
      {
        number: 3,
        title: 'Sử dụng trên Điện thoại di động',
        action: 'Giao diện tự động tối ưu từ 360px trở lên với menu gọn nhẹ, nút chạm ≥44px.',
        image: '/images/guides/teacher/teacher-03-dashboard-mobile.webp',
        caption: 'Bảng điều khiển giáo viên trên màn hình điện thoại di động',
        viewport: 'Mobile'
      }
    ]
  },
  {
    slug: 'quan-ly-lop-hoc',
    role: 'giao-vien',
    roleLabel: 'Giáo viên',
    badge: 'Lớp học',
    title: 'Quản lý Lớp học, Lộ trình & Nhận xét học sinh',
    description: 'Tạo lớp học mới, lấy mã mời 6 ký tự hoặc link mời /j/{token}, duyệt học sinh và theo dõi lộ trình.',
    steps: [
      {
        number: 1,
        title: 'Mở danh sách Lớp học',
        action: 'Chọn mục "Lớp học" để xem toàn bộ các lớp đang hoạt động hoặc đã lưu trữ.',
        image: '/images/guides/teacher/teacher-04-class-list-desktop.webp',
        caption: 'Danh sách lớp học đang giảng dạy',
        viewport: 'Desktop'
      },
      {
        number: 2,
        title: 'Quản lý Chi tiết Lớp học & Lộ trình',
        action: 'Mở lớp học để đăng bảng tin, quản lý lộ trình học tập từng chặng và xem bảng điểm.',
        image: '/images/guides/teacher/teacher-07-class-detail-overview.webp',
        caption: 'Không gian chi tiết lớp học',
        viewport: 'Desktop'
      }
    ]
  },
  {
    slug: 'kho-hoc-lieu',
    role: 'giao-vien',
    roleLabel: 'Giáo viên',
    badge: 'Học liệu',
    title: 'Quản lý Kho học liệu & Google Drive cá nhân',
    description: 'Lưu trữ bài giảng, tài liệu PDF/Word/Media và đồng bộ Google Drive cá nhân theo từng lớp.',
    steps: [
      {
        number: 1,
        title: 'Mở Kho học liệu',
        action: 'Chọn "Kho học liệu" để biên soạn bài giảng và đính kèm tệp lên Google Drive.',
        image: '/images/guides/teacher/teacher-11-content-library-desktop.webp',
        caption: 'Kho học liệu cá nhân',
        viewport: 'Desktop'
      }
    ]
  },
  {
    slug: 'giao-va-cham-bai-tap',
    role: 'giao-vien',
    roleLabel: 'Giáo viên',
    badge: 'Bài tập',
    title: 'Giao Bài tập & Chấm bài cho Học sinh',
    description: 'Tạo bài tập tự luận/nộp file, cấu hình hạn nộp, chấm điểm nháp/công bố và thu hồi bài chưa chấm.',
    steps: [
      {
        number: 1,
        title: 'Tạo và giao Bài tập',
        action: 'Nhập tiêu đề, thang điểm, hạn nộp và phạm vi giao cho toàn lớp hoặc học sinh được chọn.',
        image: '/images/guides/teacher/teacher-15-assignments-desktop.webp',
        caption: 'Quản lý bài tập và tiến độ nộp bài',
        viewport: 'Desktop'
      }
    ]
  },
  {
    slug: 'ngan-hang-cau-hoi',
    role: 'giao-vien',
    roleLabel: 'Giáo viên',
    badge: 'Kiểm tra',
    title: 'Tạo và quản lý Ngân hàng câu hỏi & Nhóm Cloze',
    description: 'Tạo câu hỏi đơn, nhóm đoạn văn PASSAGE/CLOZE [[n]] và nhập đề có bước xác nhận đáp án.',
    steps: [
      {
        number: 1,
        title: 'Mở Ngân hàng câu hỏi',
        action: 'Tạo ngân hàng câu hỏi, nhóm đoạn văn hoặc thêm câu hỏi trắc nghiệm mới.',
        image: '/images/guides/teacher/teacher-17-questions-desktop.webp',
        caption: 'Ngân hàng câu hỏi của Giáo viên',
        viewport: 'Desktop'
      }
    ]
  },
  {
    slug: 'de-thi-va-khao-thi',
    role: 'giao-vien',
    roleLabel: 'Giáo viên',
    badge: 'Kiểm tra',
    title: 'Tạo đề, giao bài kiểm tra và điều chỉnh điểm',
    description: 'Chọn câu hỏi từ ngân hàng, giao đề cho lớp với đồng hồ máy chủ và điều chỉnh điểm kèm lý do kiểm toán.',
    steps: [
      {
        number: 1,
        title: 'Tạo và giao đề kiểm tra',
        action: 'Chọn câu hỏi từ ngân hàng, đặt thời lượng và giao cho lớp học.',
        image: '/images/guides/teacher/teacher-19-quizzes-desktop.webp',
        caption: 'Đề kiểm tra trực tuyến',
        viewport: 'Desktop'
      }
    ]
  },
  {
    slug: 'goi-dich-vu-va-cai-dat',
    role: 'giao-vien',
    roleLabel: 'Giáo viên',
    badge: 'Cài đặt',
    title: 'Gói dịch vụ, Quota & Cài đặt tên miền riêng',
    description: 'Kiểm tra hạn mức lớp học, nâng cấp gói VietQR và cấu hình tên miền riêng của trung tâm.',
    steps: [
      {
        number: 1,
        title: 'Quản lý Gói dịch vụ & Quota',
        action: 'Theo dõi số lớp đang hoạt động và dung lượng lưu trữ theo gói cước.',
        image: '/images/guides/teacher/teacher-22-subscription-desktop.webp',
        caption: 'Quản lý gói dịch vụ và hạn mức',
        viewport: 'Desktop'
      }
    ]
  },
  {
    slug: 'bat-dau',
    role: 'hoc-sinh',
    roleLabel: 'Học sinh',
    badge: 'Cơ bản',
    title: 'Đăng nhập & Khám phá Góc học tập Học sinh',
    description: 'Đăng nhập tài khoản học sinh, xem lớp học, lịch học tuần và danh sách bài tập/bài thi.',
    steps: [
      {
        number: 1,
        title: 'Đăng nhập tài khoản Học sinh',
        action: 'Nhập tên đăng nhập/email và mật khẩu học sinh để vào góc học tập.',
        image: '/images/guides/student/student-01-login-desktop.webp',
        caption: 'Trang đăng nhập dành cho học sinh EasyConnect',
        viewport: 'Desktop'
      }
    ]
  },
  {
    slug: 'tham-gia-lop',
    role: 'hoc-sinh',
    roleLabel: 'Học sinh',
    badge: 'Lớp học',
    title: 'Tham gia Lớp học bằng Mã lớp hoặc Link mời',
    description: 'Nhập mã lớp 6 ký tự hoặc mở đường dẫn mời /j/{token} của giáo viên để vào lớp.',
    steps: [
      {
        number: 1,
        title: 'Nhập mã lớp 6 ký tự',
        action: 'Mở mục Vào lớp, nhập mã lớp do giáo viên cấp và nhấn Tham gia ngay.',
        image: '/images/guides/student/student-04-join-class-desktop.webp',
        caption: 'Màn hình nhập mã lớp học',
        viewport: 'Desktop'
      }
    ]
  },
  {
    slug: 'khong-gian-lop-hoc',
    role: 'hoc-sinh',
    roleLabel: 'Học sinh',
    badge: 'Lớp học',
    title: 'Xem Bảng tin, Bài giảng & Lộ trình lớp học',
    description: 'Theo dõi thông báo của giáo viên, tải tài liệu và xem tiến độ lộ trình cá nhân.',
    steps: [
      {
        number: 1,
        title: 'Mở không gian lớp học',
        action: 'Chọn lớp học trên Dashboard để xem bảng tin và lộ trình học.',
        image: '/images/guides/student/student-06-class-detail-desktop.webp',
        caption: 'Không gian lớp học của học sinh',
        viewport: 'Desktop'
      }
    ]
  },
  {
    slug: 'nop-bai-tap',
    role: 'hoc-sinh',
    roleLabel: 'Học sinh',
    badge: 'Bài tập',
    title: 'Làm & Nộp bài tập về nhà trực tuyến',
    description: 'Xem bài tập được giao tại /student/assignments, nộp bài trước hạn và xem phản hồi của giáo viên.',
    steps: [
      {
        number: 1,
        title: 'Mở danh sách Bài tập của tôi',
        action: 'Truy cập mục Bài tập để kiểm tra hạn nộp và gửi bài làm.',
        image: '/images/guides/student/student-08-assignments-view.webp',
        caption: 'Danh sách bài tập của học sinh',
        viewport: 'Desktop'
      }
    ]
  },
  {
    slug: 'lam-bai-kiem-tra',
    role: 'hoc-sinh',
    roleLabel: 'Học sinh',
    badge: 'Khảo thí',
    title: 'Làm bài kiểm tra trực tuyến với Đồng hồ máy chủ',
    description: 'Bắt đầu bài thi, tự động lưu đáp án an toàn lên máy chủ và nộp bài đúng hạn.',
    steps: [
      {
        number: 1,
        title: 'Làm bài và theo dõi trạng thái lưu',
        action: 'Chọn đáp án từng câu, quan sát đồng hồ đếm ngược máy chủ và nhấn Nộp bài khi hoàn tất.',
        image: '/images/guides/student/student-11-quiz-player.webp',
        caption: 'Giao diện làm bài thi trực tuyến',
        viewport: 'Desktop'
      }
    ]
  }
]
