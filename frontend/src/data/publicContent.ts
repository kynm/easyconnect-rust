export type GuideRole = 'giao-vien' | 'hoc-sinh'

export interface GuideStep {
  number: number
  title: string
  action: string
  image: string
  caption: string
  viewport: string
  details?: string[]
}

export interface GuideVideo {
  id: string
  title: string
  embed_url: string
  watch_url: string
  note?: string
}

export interface GuideArticle {
  slug: string
  role: GuideRole
  roleLabel: string
  badge: string
  title: string
  description: string
  keywords: string[]
  steps: GuideStep[]
  intro?: string
  notice?: string
  notes?: string[]
  quick_flow?: string[]
  videos: GuideVideo[]
}

export function normalizeGuideRole(role: unknown): GuideRole {
  return typeof role === 'string' && ['student', 'hoc-sinh', 'hs'].includes(role.trim().toLowerCase())
    ? 'hoc-sinh'
    : 'giao-vien'
}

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

export const GUIDE_INTRO_VIDEOS: GuideVideo[] = [
  {
    "id": "v6noxnteQ5I",
    "title": "Giới thiệu EasyConnect",
    "embed_url": "https://www.youtube-nocookie.com/embed/v6noxnteQ5I",
    "watch_url": "https://www.youtube.com/watch?v=v6noxnteQ5I&list=PLLZ5Zxejd6xE"
  },
  {
    "id": "ki6b9YM3hFY",
    "title": "Hướng dẫn nhanh EasyConnect",
    "embed_url": "https://www.youtube-nocookie.com/embed/ki6b9YM3hFY",
    "watch_url": "https://www.youtube.com/watch?v=ki6b9YM3hFY&list=PLLZ5Zxejd6xE"
  }
]

export const GUIDE_ARTICLES: GuideArticle[] = [
  {
    "slug": "bat-dau",
    "title": "Bắt đầu sử dụng & Đăng nhập cho Giáo viên",
    "description": "Hướng dẫn truy cập hệ thống, đăng nhập an toàn bằng tài khoản giáo viên và làm quen với giao diện Dashboard tổng quan.",
    "role": "giao-vien",
    "badge": "Cơ bản",
    "keywords": [
      "đăng nhập",
      "dashboard",
      "bắt đầu",
      "tổng quan",
      "giao diện",
      "mobile"
    ],
    "steps": [
      {
        "number": 1,
        "title": "Truy cập trang Đăng nhập",
        "action": "Nhập email và mật khẩu tài khoản giáo viên đã được cấp, sau đó nhấn nút \"Đăng nhập ngay\".",
        "image": "/images/guides/teacher/teacher-01-login-desktop.webp",
        "caption": "Giao diện đăng nhập hệ thống EasyConnect dành cho Giáo viên",
        "viewport": "Desktop"
      },
      {
        "number": 2,
        "title": "Khám phá Trang chủ Dashboard Giáo viên",
        "action": "Quan sát thanh điều hướng chính bên trái gồm Lớp học, Học liệu, Bài tập, Ngân hàng câu hỏi, Đề kiểm tra và các chỉ số lớp học hoạt động.",
        "image": "/images/guides/teacher/teacher-02-dashboard-desktop.webp",
        "caption": "Bảng điều khiển tổng quan (Dashboard) với đầy đủ lối tắt và thống kê",
        "viewport": "Desktop"
      },
      {
        "number": 3,
        "title": "Giao diện linh hoạt trên Điện thoại di động",
        "action": "Khi truy cập bằng smartphone, EasyConnect tự động chuyển sang giao diện mobile với menu thanh dưới tiện lợi.",
        "image": "/images/guides/teacher/teacher-03-dashboard-mobile.webp",
        "caption": "Bảng điều khiển giáo viên trên màn hình điện thoại di động (390×844)",
        "viewport": "Mobile"
      }
    ],
    "videos": [
      {
        "id": "D50B1olqlis",
        "title": "Đăng nhập hệ thống EasyConnect",
        "embed_url": "https://www.youtube-nocookie.com/embed/D50B1olqlis",
        "watch_url": "https://www.youtube.com/watch?v=D50B1olqlis&list=PLLZ5Zxejd6xE",
        "note": "Video minh họa đăng nhập bằng tài khoản học sinh. Giáo viên dùng cùng biểu mẫu và được chuyển đến Dashboard giáo viên."
      },
      {
        "id": "tnRI3dUvYf4",
        "title": "Không gian làm việc của giáo viên - EasyConnect",
        "embed_url": "https://www.youtube-nocookie.com/embed/tnRI3dUvYf4",
        "watch_url": "https://www.youtube.com/watch?v=tnRI3dUvYf4&list=PLLZ5Zxejd6xE"
      }
    ],
    "roleLabel": "Giáo viên"
  },
  {
    "slug": "quan-ly-lop-hoc",
    "title": "Quản lý Lớp học, Lộ trình & Nhận xét học sinh",
    "description": "Tạo lớp học mới, lấy mã mời học sinh tham gia, quản lý danh sách thành viên, cập nhật lộ trình học và viết nhận xét định kỳ.",
    "role": "giao-vien",
    "badge": "Lớp học",
    "keywords": [
      "lớp học",
      "tạo lớp",
      "thành viên",
      "nhận xét",
      "lộ trình",
      "mã lớp"
    ],
    "steps": [
      {
        "number": 1,
        "title": "Mở danh sách Lớp học",
        "action": "Nhấn chọn mục \"Lớp học\" trên thanh menu để xem toàn bộ danh sách các lớp đang giảng dạy và sĩ số học sinh.",
        "image": "/images/guides/teacher/teacher-04-class-list-desktop.webp",
        "caption": "Danh sách lớp học đang giảng dạy trên máy tính",
        "viewport": "Desktop"
      },
      {
        "number": 2,
        "title": "Xem danh sách lớp trên Điện thoại",
        "action": "Trên điện thoại, danh sách lớp hiển thị dạng thẻ card trực quan, có thể bấm vào từng lớp để quản lý ngay.",
        "image": "/images/guides/teacher/teacher-05-class-list-mobile.webp",
        "caption": "Giao diện danh sách lớp học hiển thị tối ưu trên thiết bị di động",
        "viewport": "Mobile"
      },
      {
        "number": 3,
        "title": "Tạo Lớp học mới",
        "action": "Nhấn nút \"Tạo lớp học mới\" góc trên bên phải, điền tên lớp, chọn khối lớp, môn học và nhấn \"Xác nhận tạo lớp\".",
        "image": "/images/guides/teacher/teacher-06-class-create-modal.webp",
        "caption": "Cửa sổ tạo lớp học mới với các trường thông tin cơ bản",
        "viewport": "Desktop"
      },
      {
        "number": 4,
        "title": "Không gian Chi tiết Lớp học",
        "action": "Nhấn vào một lớp học để mở không gian làm việc chi tiết: xem mã lớp, sao chép mã mời, quản lý bảng tin và thêm nội dung.",
        "image": "/images/guides/teacher/teacher-07-class-detail-overview.webp",
        "caption": "Màn hình chi tiết lớp học với các công cụ điều hành toàn diện",
        "viewport": "Desktop"
      },
      {
        "number": 5,
        "title": "Chi tiết lớp học trên Điện thoại",
        "action": "Giao diện mobile hiển thị tóm tắt sĩ số, mã tham gia và các nút điều hướng nhanh ở dạng cuộn mượt mà.",
        "image": "/images/guides/teacher/teacher-08-class-detail-mobile.webp",
        "caption": "Giao diện chi tiết lớp học thu gọn trên màn hình điện thoại",
        "viewport": "Mobile"
      },
      {
        "number": 6,
        "title": "Viết nhận xét định kỳ cho Học sinh",
        "action": "Nhấn nút \"Nhận xét học sinh\" để nhập nhận xét học tập, thái độ và tạo thẻ nhận xét chia sẻ tới phụ huynh.",
        "image": "/images/guides/teacher/teacher-09-class-student-comments.webp",
        "caption": "Cửa sổ nhận xét học sinh định kỳ và xuất phiếu đánh giá",
        "viewport": "Desktop"
      },
      {
        "number": 7,
        "title": "Theo dõi Lộ trình học tập (Roadmap)",
        "action": "Nhấn mục \"Lộ trình học tập\" để thiết lập các chặng kiến thức, đánh dấu hoàn thành và theo dõi tiến độ cả lớp.",
        "image": "/images/guides/teacher/teacher-10-class-roadmap.webp",
        "caption": "Quản lý lộ trình học tập từng chặng của lớp học",
        "viewport": "Desktop"
      }
    ],
    "videos": [],
    "roleLabel": "Giáo viên"
  },
  {
    "slug": "kho-hoc-lieu",
    "title": "Quản lý Kho học liệu & Tệp tin tài liệu",
    "description": "Lưu trữ bài giảng, tài liệu PDF, bài tập mẫu và kết nối lưu trữ đám mây Google Drive an toàn.",
    "role": "giao-vien",
    "badge": "Học liệu",
    "keywords": [
      "học liệu",
      "bài giảng",
      "tài liệu",
      "kho lưu trữ",
      "google drive",
      "tệp tin"
    ],
    "steps": [
      {
        "number": 1,
        "title": "Mở Kho học liệu (My Content)",
        "action": "Nhấn chọn \"Kho học liệu\" trên thanh menu để xem danh sách các bài giảng và tài liệu đã biên soạn.",
        "image": "/images/guides/teacher/teacher-11-content-library-desktop.webp",
        "caption": "Kho học liệu cá nhân với các bài giảng đã lưu",
        "viewport": "Desktop"
      },
      {
        "number": 2,
        "title": "Xem Kho học liệu trên Điện thoại",
        "action": "Giao diện di động giúp giáo viên dễ dàng duyệt qua các bài giảng đã soạn ngay trên smartphone.",
        "image": "/images/guides/teacher/teacher-12-content-library-mobile.webp",
        "caption": "Duyệt kho học liệu trên điện thoại thông minh",
        "viewport": "Mobile"
      },
      {
        "number": 3,
        "title": "Quản lý Tệp tin & Tích hợp Đám mây",
        "action": "Chuyển sang tab \"Tệp tin / Kho lưu trữ\" để xem dung lượng sử dụng, tải tài liệu lên hoặc kết nối Google Drive.",
        "image": "/images/guides/teacher/teacher-14-content-storage-files.webp",
        "caption": "Không gian quản lý tệp tin và trạng thái liên kết lưu trữ",
        "viewport": "Desktop"
      }
    ],
    "videos": [],
    "roleLabel": "Giáo viên"
  },
  {
    "slug": "giao-va-cham-bai-tap",
    "title": "Giao Bài tập & Chấm bài cho Học sinh",
    "description": "Tạo bài tập tự luận hoặc thực hành, chỉ định lớp nhận bài, thiết lập hạn nộp và theo dõi bài nộp của học sinh.",
    "role": "giao-vien",
    "badge": "Bài tập",
    "keywords": [
      "bài tập",
      "giao bài",
      "chấm bài",
      "hạn nộp",
      "bài nộp"
    ],
    "steps": [
      {
        "number": 1,
        "title": "Mở mục Bài tập & Chấm bài",
        "action": "Nhấp vào \"Bài tập & Chấm bài\" trên thanh menu bên trái để xem danh sách bài tập đã phát hành và tiến độ nộp bài.",
        "image": "/images/guides/teacher/teacher-15-assignments-desktop.webp",
        "caption": "Danh sách bài tập và thống kê số học sinh đã nộp bài",
        "viewport": "Desktop"
      },
      {
        "number": 2,
        "title": "Tạo Bài tập mới và cấu hình hạn nộp",
        "action": "Nhấn nút \"Tạo bài tập\", nhập tiêu đề bài tập, hướng dẫn làm bài, đính kèm tệp đề bài và chọn hạn chót nộp bài.",
        "image": "/images/guides/teacher/teacher-16-assignment-create-modal.webp",
        "caption": "Biểu mẫu tạo bài tập mới giao tới từng lớp học",
        "viewport": "Desktop"
      }
    ],
    "videos": [
      {
        "id": "zU3GgP0Gzp4",
        "title": "Hướng dẫn giáo viên tạo và giao bài tập cho học sinh - EasyConnect",
        "embed_url": "https://www.youtube-nocookie.com/embed/zU3GgP0Gzp4",
        "watch_url": "https://www.youtube.com/watch?v=zU3GgP0Gzp4&list=PLLZ5Zxejd6xE"
      }
    ],
    "roleLabel": "Giáo viên"
  },
  {
    "slug": "ngan-hang-cau-hoi",
    "title": "Tạo và quản lý Ngân hàng câu hỏi",
    "description": "Tạo câu hỏi đơn, nhóm câu hỏi dùng chung đoạn văn, nhập hàng loạt và quản lý đúng theo giao diện hiện tại của EasyConnect.",
    "role": "giao-vien",
    "badge": "Kiểm tra",
    "keywords": [
      "câu hỏi",
      "ngân hàng câu hỏi",
      "trắc nghiệm",
      "đúng sai",
      "điền khuyết",
      "tự luận",
      "cloze",
      "excel",
      "dán hàng loạt"
    ],
    "quick_flow": [
      "Ngân hàng câu hỏi",
      "Thêm câu hỏi",
      "Nhập nội dung",
      "Chọn đáp án",
      "Lưu câu hỏi"
    ],
    "intro": "Trên máy tính, mở nhóm “Kiểm tra & Đánh giá” ở menu trái. Trên điện thoại, mở menu “Thêm”, rồi chọn “Ngân hàng câu hỏi”.",
    "notice": "Giao diện hiện tại chưa có trường môn học, khối/lớp, chủ đề hoặc tải ảnh trong form câu hỏi đơn. Không tìm thấy nút sửa, sao chép hay chọn nhiều câu hỏi đơn; vì vậy hướng dẫn này không mô tả các thao tác đó.",
    "notes": [
      "Kiểm tra dấu ✓ Đúng trước khi lưu câu trắc nghiệm; câu nhiều đáp án có thể chọn nhiều phương án đúng.",
      "Câu Trả lời ngắn và Tự luận được ghi rõ là chấm tay; form hiện không yêu cầu nhập đáp án mẫu.",
      "Câu hỏi đơn chỉ có thao tác xóa. Hệ thống hỏi xác nhận trước khi xóa.",
      "Ảnh trong câu hỏi chưa được hỗ trợ ở form hiện tại. Không kéo thả, dán ảnh hoặc chèn URL ảnh vào ô nội dung."
    ],
    "steps": [
      {
        "number": 1,
        "title": "Mở Ngân hàng câu hỏi",
        "action": "Chọn “Ngân hàng câu hỏi”. Phần đầu màn hình là trình quản lý Nhóm câu hỏi; phía dưới là kho câu hỏi đơn, ba nút nhập liệu và bộ lọc.",
        "image": "/images/guides/teacher/teacher-17-questions-desktop.webp",
        "caption": "Màn hình thật: Ngân hàng câu hỏi của Giáo viên.",
        "viewport": "Desktop",
        "details": [
          "① Nhóm câu hỏi dùng chung đoạn văn",
          "② Dán hàng loạt",
          "③ Nhập câu hỏi từ Excel",
          "④ Thêm câu hỏi",
          "⑤ Tìm kiếm, lọc loại và độ khó"
        ]
      },
      {
        "number": 2,
        "title": "Tạo một câu hỏi mới",
        "action": "Nhấn “+ Thêm câu hỏi”. Chọn Loại câu hỏi, nhập Điểm mặc định, Nội dung câu hỏi và Lời giải thích chi tiết (không bắt buộc). Nhấn “Lưu câu hỏi” khi hoàn tất.",
        "image": "/images/guides/teacher/teacher-18-question-create-modal.webp",
        "caption": "Biểu mẫu thật “Thêm câu hỏi mới”; các trường thay đổi theo loại câu hỏi.",
        "viewport": "Desktop",
        "details": [
          "① Chọn một trong 6 loại câu hỏi",
          "② Nhập điểm mặc định",
          "③ Nhập nội dung",
          "④ Khai báo đáp án nếu loại câu yêu cầu",
          "⑤ Nhập lời giải thích và lưu"
        ]
      },
      {
        "number": 3,
        "title": "Nhập đúng theo từng loại câu hỏi",
        "action": "Trắc nghiệm 1 đáp án và Đúng/Sai dùng nút tròn để chọn một đáp án đúng. Trắc nghiệm nhiều đáp án dùng ô vuông để chọn nhiều đáp án. Điền khuyết nhập một từ/cụm từ được chấp nhận. Trả lời ngắn và Tự luận là câu chấm tay.",
        "image": "/images/guides/teacher/teacher-18-question-create-modal.webp",
        "caption": "Danh sách loại câu hỏi được xác minh trực tiếp từ biểu mẫu.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Trắc nghiệm 1 đáp án",
          "Trắc nghiệm nhiều đáp án",
          "Đúng / Sai",
          "Điền khuyết",
          "Trả lời ngắn (Chấm tay)",
          "Tự luận (Chấm tay)"
        ]
      },
      {
        "number": 4,
        "title": "Tạo Nhóm câu hỏi dùng chung đoạn văn",
        "action": "Ở đầu trang, nhấn “Tạo nhóm câu hỏi”. Chọn READING, CLOZE hoặc SHARED_CONTENT; nhập tiêu đề và nội dung dùng chung, thêm từng câu hỏi, rồi chuyển sang bước Kiểm tra & Lưu. Với CLOZE, dùng ký hiệu [[n]] cho vị trí ô trống.",
        "image": "/images/guides/teacher/teacher-17-questions-desktop.webp",
        "caption": "Khu vực Nhóm câu hỏi nằm ngay trên kho câu hỏi đơn.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Nhóm có thể sửa, nhân bản, xuất JSON và xóa",
          "Có thể nhập nhóm từ JSON đã xuất",
          "Câu trong nhóm được giữ liền nhau khi đưa vào đề"
        ]
      },
      {
        "number": 5,
        "title": "Nhập nhanh nhiều câu hỏi",
        "action": "Chọn “Dán hàng loạt”, dán các câu theo mẫu Question/A/B/.../ANSWER/EXPLANATION, rồi nhấn “Bóc tách & Xem trước”. Chỉ sau khi kiểm tra số câu hợp lệ mới nhấn “Lưu các câu hợp lệ vào ngân hàng”. Hoặc chọn “Nhập câu hỏi từ Excel”, tải file mẫu, điền dữ liệu và xem trước trước khi import.",
        "image": "/images/guides/teacher/teacher-17-questions-desktop.webp",
        "caption": "Hai lối nhập nhanh “Dán hàng loạt” và “Nhập câu hỏi từ Excel” trên thanh công cụ.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Excel nhận .xlsx, .xls hoặc .csv, tối đa 10 MB",
          "Màn xem trước đánh dấu từng dòng hợp lệ/lỗi",
          "Dữ liệu lỗi không được nhập vào ngân hàng"
        ]
      },
      {
        "number": 6,
        "title": "Tìm, lọc và xem câu hỏi đã tạo",
        "action": "Nhập từ khóa vào “Tìm kiếm nội dung câu hỏi…”, sau đó lọc theo Loại câu hoặc Độ khó. Mỗi thẻ hiển thị loại, độ khó, điểm, nội dung, các phương án, đáp án đúng và lời giải nếu có.",
        "image": "/images/guides/teacher/teacher-17-questions-desktop.webp",
        "caption": "Bộ lọc và danh sách câu hỏi hiển thị dạng thẻ, tự xuống một cột trên mobile.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Lọc loại: 6 loại câu hỏi",
          "Lọc độ khó: Dễ, Trung bình, Khó",
          "Có phân trang khi danh sách dài",
          "Nút Xóa nằm ở góc phải mỗi thẻ"
        ]
      }
    ],
    "videos": [
      {
        "id": "VEr9DsYClYg",
        "title": "Hướng dẫn giáo viên tạo ngân hàng câu hỏi - EasyConnect",
        "embed_url": "https://www.youtube-nocookie.com/embed/VEr9DsYClYg",
        "watch_url": "https://www.youtube.com/watch?v=VEr9DsYClYg&list=PLLZ5Zxejd6xE"
      }
    ],
    "roleLabel": "Giáo viên"
  },
  {
    "slug": "import-bo-de",
    "title": "Nhập đề từ Word/Excel để tạo bài kiểm tra",
    "description": "Hướng dẫn giáo viên tải đề DOCX hoặc XLSX, kiểm tra nhóm đọc hiểu, sửa câu hỏi, xác nhận đáp án, lưu bản nháp và tạo đề kiểm tra trên EasyConnect.",
    "role": "giao-vien",
    "badge": "Nhập đề",
    "keywords": [
      "import",
      "Word",
      "Excel",
      "DOCX",
      "XLSX",
      "đề thi",
      "đọc hiểu",
      "đáp án",
      "bản nháp",
      "mẫu import"
    ],
    "intro": "Trên máy tính, chọn Nhập đề từ Word/Excel ở menu trái. Trên điện thoại, mở menu Thêm rồi chọn Nhập đề từ Word/Excel. Chuẩn bị tệp DOCX hoặc XLSX tối đa 5 MiB; nếu chưa có cấu trúc phù hợp, tải mẫu ngay trong màn hình import.",
    "quick_flow": [
      "Tải tài liệu",
      "Kiểm tra nhận diện",
      "Sửa và xác nhận",
      "Lưu bản nháp",
      "Tạo đề kiểm tra"
    ],
    "notice": "Hiện hỗ trợ DOCX và XLSX. Ô nhập JSON và quản lý mẫu cá nhân đã được bỏ khỏi màn hình giáo viên. DOC, PDF và ZIP chưa được import. Trước mỗi đoạn đọc/điền khuyết mới, đặt chỉ dẫn riêng với phạm vi câu như questions 7 to 12 hoặc numbered blanks from 7 to 12; dòng trống hay in đậm đơn thuần không đủ phân tách. Không có đáp án thì hệ thống giữ trạng thái thiếu, không tự đoán.",
    "steps": [
      {
        "number": 1,
        "title": "Mở Nhập đề từ Word/Excel",
        "action": "Đăng nhập bằng tài khoản giáo viên và chọn Nhập đề từ Word/Excel. Màn hình gồm bốn bước: Tải tài liệu, Phân tích, Kiểm tra và sửa, Lưu và tạo đề.",
        "image": "/images/guides/teacher/smart-import/01-open.webp",
        "caption": "Màn hình Nhập đề từ Word/Excel với bốn bước thực hiện.",
        "viewport": "Desktop",
        "details": [
          "Trên điện thoại, mở menu Thêm để tìm chức năng.",
          "Các bản import trước được liệt kê trong Tài liệu đã nhập & Bản nháp."
        ]
      },
      {
        "number": 2,
        "title": "Chọn tệp Word hoặc Excel",
        "action": "Giữ Mẫu hệ thống — nhận diện Word thông thường nếu không có mẫu nhận diện khác, rồi chọn tệp từ máy tính. Có thể tải mẫu Word hoặc Excel theo dạng bài cần dùng. Nhấn Phân tích tài liệu sau khi tệp tải lên xong.",
        "image": "/images/guides/teacher/smart-import/02-upload.webp",
        "caption": "Chọn mẫu nhận diện và tải tệp DOCX minh họa.",
        "viewport": "Desktop",
        "details": [
          "Đặt Tên bộ đề (tối đa 200 ký tự), gợi ý từ tên tệp. Chọn tài liệu hoặc kéo thả DOCX/XLSX, đợi tiến độ tải xong; Xóa tệp / chọn lại khi chọn nhầm. Giới hạn 5 MiB, 500 câu.",
          "Mỗi đoạn dùng chung nên có dòng hướng dẫn nêu phạm vi, ví dụ: Read the following passage and answer questions from 7 to 12, hoặc numbered blanks from 7 to 12. Chỉ xuống dòng hoặc để dòng trống không đủ để tách nhóm chắc chắn.",
          "Word: gõ Câu 1. hoặc Question 1. trực tiếp, A./B./C./D. tách dòng; không dùng đánh số tự động. Sau phương án mỗi câu có thể thêm Đáp án: A hoặc Answer: A. In đậm/gạch chân lựa chọn không xác định đáp án đúng. Sau chỉ dẫn phạm vi, đặt tiêu đề đoạn trên dòng riêng, căn giữa và in đậm."
        ]
      },
      {
        "number": 3,
        "title": "Kiểm tra kết quả phân tích",
        "action": "So sánh số câu và số nhóm với tài liệu gốc. Kiểm tra số câu có đáp án cùng các mục cần xem lại. Đề minh họa có ba câu, một nhóm đọc hiểu và chưa có đáp án. Chọn Kiểm tra và chỉnh sửa để tiếp tục.",
        "image": "/images/guides/teacher/smart-import/03-analysis.webp",
        "caption": "Kết quả nhận diện ba câu hỏi và một nhóm nội dung dùng chung.",
        "viewport": "Desktop",
        "details": [
          "Excel: tải mẫu đúng dạng, giữ cột number, type, content, A, B, C, D, answer, score, group, passage; dùng một sheet và không nhập công thức. Mỗi hàng là một câu: number là số câu, content là nội dung, A–D là lựa chọn, answer là A hoặc A,C, score là điểm. type dùng giá trị trong mẫu như SINGLE_CHOICE, MULTIPLE_CHOICE, TRUE_FALSE. Các câu cùng đoạn dùng cùng group, đặt passage ở hàng đầu nhóm và xếp liên tiếp; kiểm tra lại dạng nhóm sau phân tích.",
          "Cảnh báo có vị trí nguồn giúp đối chiếu tài liệu.",
          "Nếu không nhận diện đúng, sửa trong bản nháp trước khi hoàn tất."
        ]
      },
      {
        "number": 4,
        "title": "Sửa thông tin đề và đoạn văn dùng chung",
        "action": "Mở Thông tin bộ đề để sửa tên, môn học, khối lớp và thời lượng. Trong Quản lý các nhóm nội dung, kiểm tra Tên nhóm, Dạng nhóm và Đoạn văn / hướng dẫn. Nhấn tên nhóm trên thẻ câu hỏi để xem đoạn văn trong cửa sổ riêng.",
        "image": "/images/guides/teacher/smart-import/04-editor.webp",
        "caption": "Thông tin bộ đề và nhóm nội dung nằm trong phần có thể mở rộng.",
        "viewport": "Desktop",
        "details": [
          "Danh sách câu mặc định thu gọn; chọn Chỉnh sửa chi tiết câu này hoặc Mở rộng tất cả. Văn bản gốc nằm trong mục Trích xuất an toàn từ tệp gốc phía dưới.",
          "Có thể thêm nhóm, đổi nhóm của câu; các câu cùng nhóm phải nằm liên tiếp.",
          "Cloze dùng [[1]], [[2]]… trong đoạn và Số blank tương ứng trên câu. Số token bằng số câu trong nhóm; blank duy nhất và khớp token. Nếu đoạn mới lẫn vào phương án D của câu trước, sửa chỉ dẫn phạm vi trong Word rồi nhập lại, hoặc sửa đoạn/phương án và nhóm trong nháp."
        ]
      },
      {
        "number": 5,
        "title": "Chỉnh từng câu và xác nhận đáp án",
        "action": "Chọn Chỉnh sửa chi tiết câu này để sửa số câu, loại câu, nhóm, điểm, nội dung và phương án. Chọn đáp án đúng; lựa chọn hợp lệ sẽ tự được xác nhận, không cần nhấn nút riêng. Lặp lại với mọi câu; có thể bật Chỉ hiện câu cần kiểm tra để tập trung xử lý lỗi.",
        "image": "/images/guides/teacher/smart-import/05-answers.webp",
        "caption": "Câu đầu tiên đã chọn đáp án B và được giáo viên xác nhận.",
        "viewport": "Desktop",
        "details": [
          "Đáp án lấy từ tài liệu cần giáo viên kiểm tra và chọn lại.",
          "Sửa nội dung, loại câu hoặc phương án sẽ yêu cầu kiểm tra và chọn lại đáp án.",
          "Dùng tìm kiếm theo nội dung/số câu, lọc trạng thái hoặc nhóm; bỏ bộ lọc để rà toàn bộ đề. Nút trên thẻ hỗ trợ di chuyển, nhân bản, xóa; Thêm câu hỏi mới ở thanh danh sách."
        ]
      },
      {
        "number": 6,
        "title": "Lưu bản nháp và mở lại",
        "action": "Nhấn Lưu bản nháp để giữ chỉnh sửa, kể cả khi còn thiếu đáp án. Lần sau mở Nhập đề từ Word/Excel, kéo xuống Tài liệu đã nhập & Bản nháp và nhấn Tiếp tục chỉnh sửa ở đúng bộ đề.",
        "image": "/images/guides/teacher/smart-import/06-recent.webp",
        "caption": "Chọn bản import đã lưu để tiếp tục kiểm tra và chỉnh sửa.",
        "viewport": "Desktop",
        "details": [
          "Tải lại cùng một tệp sẽ mở bản import hiện có thay vì tạo trùng.",
          "Xuất JSON bản đã lưu dùng để sao lưu nội dung và định danh câu."
        ]
      },
      {
        "number": 7,
        "title": "Xem trước nội dung",
        "action": "Chọn Xem trước nội dung học sinh để rà thứ tự câu và các lựa chọn; mở tên nhóm trên câu để xem đoạn văn. Khi cần sửa, chọn Quay lại chỉnh sửa. Sau khi kiểm tra xong, nhấn Lưu và tiếp tục.",
        "image": "/images/guides/teacher/smart-import/07-preview.webp",
        "caption": "Xem trước đoạn văn cùng các câu hỏi theo thứ tự của đề.",
        "viewport": "Desktop",
        "details": [
          "Đây là bản xem trước nội dung, không phải màn hình làm bài có đồng hồ.",
          "Đáp án đúng không được đánh dấu trong phần xem trước."
        ]
      },
      {
        "number": 8,
        "title": "Hoàn tất import và tạo đề kiểm tra",
        "action": "Kiểm tra thông tin đề và xử lý toàn bộ lỗi. Chọn ngân hàng đích nếu có, hoặc để Ngân hàng cá nhân. Đặt Tên bài kiểm tra riêng nếu cần; bật Tạo đề kiểm tra mới cùng lúc rồi nhấn Lưu vào ngân hàng câu hỏi. Màn hình thông báo số câu đã lưu khi thành công.",
        "image": "/images/guides/teacher/smart-import/08-complete.webp",
        "caption": "Import thành công: ba câu đã được lưu vào ngân hàng.",
        "viewport": "Desktop",
        "details": [
          "Bước cuối vẫn có Thêm hoặc sửa đáp án và Xem đoạn văn liên quan. Đọc từng lỗi phía trên nút lưu; hệ thống từ chối lưu khi còn thiếu đáp án, chưa xác nhận hoặc sai nhóm.",
          "Bỏ chọn tạo đề nếu chỉ cần lưu câu vào ngân hàng.",
          "Sau khi hoàn tất, mở Đề kiểm tra & Kết quả và dùng Giao cho lớp; tắt trộn câu/phương án khi cần giữ thứ tự gốc."
        ]
      },
      {
        "number": 9,
        "title": "Quản lý và xóa tài liệu đã nhập",
        "action": "Trong Tài liệu đã nhập & Bản nháp, tìm tên, lọc môn/trạng thái và sắp xếp mới nhất hoặc cũ nhất. Nhấn biểu tượng bút hoặc menu ba chấm → Đổi tên. Bản nháp có Tiếp tục chỉnh sửa; menu ba chấm có Xóa bản nháp. Tài liệu hoàn tất có Xóa đề đã nhập và yêu cầu xác nhận; đề đã giao lớp không được xóa.",
        "image": "/images/guides/teacher/smart-import/09-manage.webp",
        "caption": "Tìm kiếm, lọc trạng thái, đổi tên và quản lý tài liệu đã nhập.",
        "viewport": "Desktop",
        "details": [
          "Xóa tài liệu hoàn tất sẽ xóa cả đề đã tạo nếu chưa giao cho lớp.",
          "Câu hỏi và nhóm câu hỏi trong ngân hàng vẫn được giữ để tái sử dụng.",
          "Đổi tên bộ đề không đổi tên bài kiểm tra đã tạo hoặc câu hỏi; danh sách phân trang 10 bộ đề. Kiểm tra tên trước khi xác nhận xóa."
        ]
      }
    ],
    "notes": [
      "Đã hỗ trợ hoàn tất trắc nghiệm một đáp án, nhiều đáp án và đúng/sai. Đọc hiểu, điền từ hoặc sắp xếp có lựa chọn dùng cùng cơ chế chọn đáp án.",
      "Các dạng nhập tự do như điền từ, nối cặp, sắp xếp trực tiếp, trả lời ngắn và tự luận hiện chỉ lưu nháp trong module này, chưa hoàn tất import.",
      "Nguồn Word được lưu riêng trong 30 ngày; bản nháp và nội dung trích xuất vẫn được giữ để tiếp tục chỉnh sửa.",
      "Đề trong video là dữ liệu minh họa. Luôn đối chiếu tài liệu và đáp án của thầy cô trước khi giao bài cho học sinh."
    ],
    "videos": [
      {
        "id": "8o2NH4vXdXo",
        "title": "Thực hành Nhập đề từ Word/Excel trên EasyConnect",
        "embed_url": "https://www.youtube-nocookie.com/embed/8o2NH4vXdXo",
        "watch_url": "https://www.youtube.com/watch?v=8o2NH4vXdXo"
      }
    ],
    "roleLabel": "Giáo viên"
  },
  {
    "slug": "moi-hoc-sinh-qua-link",
    "title": "Mời học sinh tham gia lớp học qua Liên kết Public & Mã QR",
    "description": "Hướng dẫn giáo viên tạo link mời public (/j/{token}), bật/tắt liên kết, đặt chế độ tự động hoặc duyệt học sinh, tạo mã QR và duyệt yêu cầu tham gia lớp học trên EasyConnect.",
    "role": "giao-vien",
    "badge": "Lớp học",
    "keywords": [
      "link lớp học",
      "mời học sinh",
      "chia sẻ lớp học",
      "mã QR",
      "duyệt học sinh",
      "public link",
      "tham gia lớp"
    ],
    "intro": "Tính năng Liên kết mời tham gia lớp học giúp giáo viên nhanh chóng gửi lời mời qua Zalo, Messenger hoặc trình chiếu mã QR trên lớp. Học sinh chỉ cần bấm liên kết hoặc quét mã QR để gửi yêu cầu gia nhập lớp an toàn và tiện lợi.",
    "quick_flow": [
      "Mở lớp học",
      "Chia sẻ lớp học",
      "Cấu hình duyệt & sĩ số",
      "Sao chép link hoặc QR",
      "Duyệt học sinh vào lớp"
    ],
    "notice": "Liên kết mời có định dạng bảo mật /j/{token} (mã hóa SHA-256 trên hệ thống). Giáo viên có thể bật hoặc tắt liên kết bất kỳ lúc nào, hoặc tạo lại liên kết mới để vô hiệu hóa hoàn toàn link cũ. Mọi yêu cầu tham gia đều được bảo vệ chặt chẽ và không làm lộ thông tin cá nhân của các thành viên khác.",
    "steps": [
      {
        "number": 1,
        "title": "Mở trang chi tiết Lớp học và chọn \"Chia sẻ lớp học\"",
        "action": "Đăng nhập vào tài khoản Giáo viên, chọn mục \"Lớp học\" trên thanh menu bên trái, nhấp vào lớp học cần chia sẻ rồi nhấn nút \"Chia sẻ lớp học\" trên thanh công cụ quản lý.",
        "image": "/images/guides/teacher/invite-link/01-open-share-modal.webp",
        "caption": "Nút \"Chia sẻ lớp học\" hiển thị nổi bật trên thanh công cụ chi tiết lớp học.",
        "viewport": "Desktop",
        "details": [
          "Trên giao diện máy tính, nút \"Chia sẻ lớp học\" nằm cạnh nút \"Sửa thông tin\" và \"Nhận xét học sinh\".",
          "Chỉ giáo viên phụ trách lớp mới có quyền cấu hình liên kết và duyệt học sinh."
        ]
      },
      {
        "number": 2,
        "title": "Bật liên kết mời và cấu hình Chế độ tham gia",
        "action": "Trong cửa sổ Chia sẻ lớp học, bật công tắc \"Kích hoạt liên kết mời\". Chọn chế độ tham gia phù hợp: \"Tự động tham gia\" (học sinh vào lớp ngay) hoặc \"Giáo viên phê duyệt\" (học sinh cần chờ duyệt).",
        "image": "/images/guides/teacher/invite-link/02-configure-invite.webp",
        "caption": "Cấu hình chế độ tham gia: Tự động tham gia hoặc Giáo viên phê duyệt.",
        "viewport": "Desktop",
        "details": [
          "Chế độ \"Giáo viên phê duyệt\": Thích hợp cho lớp học nội bộ hoặc lớp chọn, giáo viên kiểm tra danh tính trước khi đồng ý.",
          "Chế độ \"Tự động tham gia\": Thích hợp cho các buổi học chung, học sinh đăng nhập là vào lớp ngay mà không cần chờ.",
          "Có thể tùy chọn thiết lập Ngày hết hạn liên kết và Giới hạn sĩ số tối đa tham gia qua link."
        ]
      },
      {
        "number": 3,
        "title": "Sao chép liên kết hoặc Quét mã QR",
        "action": "Nhấn nút \"Sao chép link\" để lấy đường dẫn dạng /j/{token} gửi qua Zalo/nhóm phụ huynh, hoặc tải mã QR về máy để trình chiếu tại phòng học.",
        "image": "/images/guides/teacher/invite-link/03-copy-link-qr.webp",
        "caption": "Đường dẫn liên kết /j/{token} và mã QR sắc nét hỗ trợ quét tức thì.",
        "viewport": "Desktop",
        "details": [
          "Hệ thống hiển thị thông báo đã sao chép liên kết vào clipboard ngay khi bấm.",
          "Nếu liên kết cũ bị chia sẻ ra ngoài ngoài ý muốn, nhấn nút \"Tạo lại liên kết\" để cấp mã mới và vô hiệu link cũ."
        ]
      },
      {
        "number": 4,
        "title": "Học sinh mở liên kết và xác nhận tham gia",
        "action": "Học sinh mở liên kết mời trên điện thoại hoặc máy tính, xem thông tin lớp (Tên lớp, Giáo viên, Số lượng thành viên) và bấm nút \"Tham gia lớp học\".",
        "image": "/images/guides/teacher/invite-link/04-student-landing-page.webp",
        "caption": "Trang chào đón học sinh với giao diện responsive, tối ưu hoàn hảo trên điện thoại di động.",
        "viewport": "Desktop / Mobile",
        "details": [
          "Học sinh có hai lựa chọn minh bạch: \"Tham gia lớp học\" hoặc \"Không tham gia\".",
          "Nếu học sinh chưa đăng nhập, hệ thống chuyển hướng đến đăng nhập an toàn rồi tự động quay lại trang lời mời.",
          "Học sinh không thể xem danh sách thành viên hay thông tin cá nhân của người khác trước khi được chấp thuận."
        ]
      },
      {
        "number": 5,
        "title": "Học sinh nhận thông báo Chờ duyệt hoặc Vào lớp ngay",
        "action": "Ở chế độ phê duyệt, học sinh nhận thông báo \"Yêu cầu đã được gửi! Vui lòng chờ giáo viên phụ trách duyệt vào lớp\". Ở chế độ tự động, học sinh được chuyển thẳng vào không gian lớp học.",
        "image": "/images/guides/teacher/invite-link/05-student-status-feedback.webp",
        "caption": "Màn hình thông báo trạng thái yêu cầu rõ ràng, thân thiện với học sinh.",
        "viewport": "Mobile / Desktop",
        "details": [
          "Hệ thống ngăn chặn gửi yêu cầu trùng lặp một cách tự động.",
          "Học sinh đã là thành viên sẽ thấy thông báo đã tham gia kèm nút mở lớp học ngay."
        ]
      },
      {
        "number": 6,
        "title": "Giáo viên kiểm tra và Duyệt yêu cầu vào lớp",
        "action": "Giáo viên mở tab \"Yêu cầu chờ duyệt\" trong cửa sổ Chia sẻ lớp học, kiểm tra tên học sinh và email, sau đó bấm nút \"Chấp nhận\" để thêm học sinh vào danh sách lớp hoặc \"Từ chối\" nếu không thuộc lớp.",
        "image": "/images/guides/teacher/invite-link/06-teacher-approve-request.webp",
        "caption": "Danh sách học sinh chờ duyệt với thao tác Chấp nhận / Từ chối một chạm.",
        "viewport": "Desktop",
        "details": [
          "Ngay sau khi bấm \"Chấp nhận\", học sinh lập tức xuất hiện trong danh sách thành viên chính thức của lớp.",
          "Badge số lượng yêu cầu chờ duyệt hiển thị trực quan để giáo viên không bỏ sót học sinh nào."
        ]
      }
    ],
    "notes": [
      "Bảo mật tuyệt đối: Mã token tạo bằng thuật toán ngẫu nhiên bảo mật cao (CSPRNG), hoàn toàn không thể đoán mò ID lớp.",
      "Chủ động kiểm soát: Khi khóa liên kết (Tắt kích hoạt), người lạ không thể gửi yêu cầu tham gia dù vẫn giữ link cũ.",
      "Sĩ số tối đa: Nếu thiết lập giới hạn thành viên, hệ thống sẽ tự động khóa nhận thêm khi lớp đã đủ số lượng quy định.",
      "Mã QR tiện lợi: Giáo viên có thể in mã QR dán tại bảng tin lớp học hoặc trình chiếu đầu giờ để học sinh dùng camera điện thoại quét tham gia nhanh chóng."
    ],
    "videos": [
      {
        "id": "qV5SC2Br-3M",
        "title": "Mời học sinh vào lớp qua link - EasyConnect",
        "embed_url": "https://www.youtube-nocookie.com/embed/qV5SC2Br-3M",
        "watch_url": "https://www.youtube.com/watch?v=qV5SC2Br-3M"
      }
    ],
    "roleLabel": "Giáo viên"
  },
  {
    "slug": "chuyen-doi-khong-gian",
    "title": "Chuyển đổi Không gian Giáo viên / Học sinh & Tự kích hoạt Không gian giảng dạy",
    "description": "Hướng dẫn chuyển đổi linh hoạt hai chiều giữa Không gian Giáo viên và Không gian Học sinh trên cùng một tài khoản, cùng tính năng 1-Click tự kích hoạt không gian giảng dạy cá nhân.",
    "role": "giao-vien",
    "badge": "Không gian",
    "keywords": [
      "chuyển đổi không gian",
      "workspace switcher",
      "không gian giáo viên",
      "không gian học sinh",
      "kích hoạt giáo viên",
      "tài khoản"
    ],
    "intro": "EasyConnect hỗ trợ người dùng chuyển đổi linh hoạt giữa Không gian Giáo viên (quản lý lớp, học liệu, bài tập, đề thi) và Không gian Học sinh (học tập, làm bài, theo dõi tiến độ) trên cùng một tài khoản mà không cần đăng xuất.",
    "quick_flow": [
      "Xem nút Không gian trên Header",
      "Mở bảng chọn không gian",
      "Chuyển sang Học sinh hoặc Giáo viên",
      "Tự kích hoạt nếu chưa có quyền",
      "Chuyển đổi hai chiều tức thì"
    ],
    "notice": "Việc chuyển đổi không gian diễn ra trên cùng một phiên làm việc an toàn. Hệ thống áp dụng chính sách phân quyền nghiêm ngặt theo từng không gian: người dùng ở vai trò nào chỉ được truy cập dữ liệu được cấp phép tương ứng.",
    "steps": [
      {
        "number": 1,
        "title": "Nút chuyển đổi không gian trên Header",
        "action": "Quan sát góc trên bên phải thanh điều hướng, nút \"Không gian\" nằm giữa biểu tượng chuông thông báo và thông tin tài khoản của bạn.",
        "image": "/images/guides/workspace/01-header-switcher-teacher.webp",
        "caption": "Nút chuyển đổi không gian dạng viên thuốc (pill) gọn gàng, hiển thị vai trò hiện tại và mũi tên mở rộng.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Hiển thị rõ ràng vai trò đang hoạt động (\"Học sinh\" hoặc \"Giáo viên\").",
          "Thiết kế đồng nhất trên cả giao diện máy tính và thiết bị di động."
        ]
      },
      {
        "number": 2,
        "title": "Mở bảng chọn và chuyển sang Không gian học sinh",
        "action": "Nhấp vào nút \"Không gian\", chọn \"Không gian học sinh\" trong danh sách. Hệ thống sẽ lập tức chuyển ngữ cảnh sang Góc học tập của học sinh.",
        "image": "/images/guides/workspace/02-switch-to-student.webp",
        "caption": "Bảng chọn không gian với mô tả chi tiết quyền hạn và dấu kiểm màu xanh tại không gian đang mở.",
        "viewport": "Desktop",
        "details": [
          "Không gian hiện tại được đánh dấu bằng dấu tích xanh nổi bật.",
          "Chuyển đổi hoàn toàn tức thì trong 1 giây mà không cần nhập lại mật khẩu."
        ]
      },
      {
        "number": 3,
        "title": "Khám phá Góc học tập và Huy hiệu vai trò",
        "action": "Tại giao diện Góc học tập học sinh, xem các lớp học đã tham gia, bài tập cần nộp và tài liệu mới. Banner chào mừng hiển thị huy hiệu \"🎓 Đang ở: Học sinh\".",
        "image": "/images/guides/workspace/03-student-dashboard-overview.webp",
        "caption": "Dashboard học sinh với huy hiệu vai trò và thẻ hành động nhanh chuyển đổi không gian.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Huy hiệu giúp bạn luôn nhận biết rõ không gian mình đang tương tác.",
          "Bố cục bảng điều khiển, nhiệm vụ tuần và điểm số của học sinh được giữ nguyên vẹn."
        ]
      },
      {
        "number": 4,
        "title": "Học sinh tự kích hoạt Không gian giáo viên (1-Click)",
        "action": "Nếu tài khoản chưa có quyền giáo viên, nhấp vào nút \"Kích hoạt không gian giáo viên\" trên bảng chọn hoặc ngay trên thẻ hành động nhanh ở banner.",
        "image": "/images/guides/workspace/04-student-activate-teacher.webp",
        "caption": "Nút kích hoạt không gian giáo viên 1-click tự động cấp quyền và thiết lập không gian cá nhân.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Không cần chờ quản trị viên phê duyệt, học sinh có thể tự bắt đầu giảng dạy hoặc tạo lớp thử nghiệm ngay.",
          "Hệ thống tự động kích hoạt gói dịch vụ FREE mặc định kèm theo không gian cá nhân."
        ]
      },
      {
        "number": 5,
        "title": "Bắt đầu sử dụng Không gian giảng dạy",
        "action": "Sau khi kích hoạt, bạn được chuyển thẳng tới Bảng điều khiển Giáo viên. Tại đây, bạn có thể tạo lớp học mới, soạn bài giảng, tạo bài tập và tổ chức thi trắc nghiệm.",
        "image": "/images/guides/workspace/05-land-teacher-dashboard.webp",
        "caption": "Bảng điều khiển giáo viên với đầy đủ chức năng quản lý lớp và học liệu được mở khóa.",
        "viewport": "Desktop",
        "details": [
          "Hệ thống ghi nhận thông báo chào mừng và hướng dẫn bắt đầu.",
          "Quyền quản trị lớp học được bảo vệ độc lập và an toàn."
        ]
      },
      {
        "number": 6,
        "title": "Chuyển đổi linh hoạt hai chiều mọi lúc",
        "action": "Khi muốn quay lại việc học, chỉ cần mở lại nút \"Không gian\" trên header và bấm chọn \"Không gian học sinh\" để quay lại tức thì.",
        "image": "/images/guides/workspace/06-switch-back-and-summary.webp",
        "caption": "Chuyển đổi hai chiều trơn tru và bảo mật tuyệt đối trên cùng một tài khoản EasyConnect.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Dữ liệu bài làm của học sinh và tài liệu của giáo viên được lưu trữ độc lập.",
          "Khi đăng xuất, mọi phiên không gian đều được đóng an toàn."
        ]
      }
    ],
    "notes": [
      "Bảo mật tuyệt đối: Mọi phiên làm việc sử dụng định danh ULID bảo mật, không để lộ ID số tự tăng nội bộ.",
      "Cách ly dữ liệu: Khi ở không gian nào, bạn chỉ có quyền truy cập dữ liệu của không gian đó, không gây nhầm lẫn điểm số hay bài tập.",
      "Tiện lợi tối đa: Không cần đăng xuất, không cần nhớ nhiều tài khoản khác nhau.",
      "Tự chủ học tập: Cho phép học sinh thử sức làm giáo viên hoặc trợ giảng thông qua cơ chế tự kích hoạt không gian cá nhân."
    ],
    "videos": [
      {
        "id": "dUNUunD2jG0",
        "title": "Hướng dẫn chuyển đổi vai trò giáo viên - học sinh - EasyConnect",
        "embed_url": "https://www.youtube-nocookie.com/embed/dUNUunD2jG0",
        "watch_url": "https://www.youtube.com/watch?v=dUNUunD2jG0"
      }
    ],
    "roleLabel": "Giáo viên"
  },
  {
    "slug": "de-thi-va-khao-thi",
    "title": "Tạo đề, giao bài kiểm tra và xem kết quả",
    "description": "Chọn câu hỏi từ ngân hàng, sắp thứ tự/chia điểm, lưu đề READY và giao đề cho lớp với cấu hình làm bài phù hợp.",
    "role": "giao-vien",
    "badge": "Kiểm tra",
    "keywords": [
      "đề thi",
      "quiz",
      "kiểm tra",
      "chọn câu hỏi",
      "giao đề",
      "xáo trộn",
      "preset",
      "phổ điểm",
      "analytics"
    ],
    "quick_flow": [
      "Đề kiểm tra & Kết quả",
      "Tạo đề thi",
      "Chọn câu/nhóm",
      "Tạo đề",
      "Giao cho lớp"
    ],
    "intro": "Hãy tạo câu hỏi trước trong Ngân hàng câu hỏi. Sau đó mở “Đề kiểm tra & Kết quả” ở cùng nhóm menu “Kiểm tra & Đánh giá”.",
    "notice": "Hệ thống hiện tạo đề và lưu ngay với trạng thái READY. Không có bước Preview riêng, không có Nháp/Xuất bản, và thời điểm mở/đóng chưa xuất hiện trong form giao đề dù component có thuộc tính tương ứng.",
    "notes": [
      "Kiểm tra số câu, thứ tự và điểm ngay trong cửa sổ “Tạo đề kiểm tra mới” trước khi nhấn “Tạo đề thi”.",
      "Tổng điểm tự chia đều nếu để trống điểm từng câu; nếu nhập điểm riêng, tổng điểm đề được tính lại từ các điểm đó.",
      "Khi giao đề, thời lượng máy chủ là căn cứ tính hết giờ; không dựa vào đồng hồ trên thiết bị học sinh.",
      "Chọn cẩn thận chính sách Xem điểm thi và Xem đáp án đúng trước khi xác nhận giao đề."
    ],
    "steps": [
      {
        "number": 1,
        "title": "Mở Đề kiểm tra & Kết quả",
        "action": "Chọn “Đề kiểm tra & Kết quả” trên menu. Màn hình liệt kê các đề đã tạo, số câu, tổng điểm, thời lượng, trạng thái, các lớp đã giao và số lượt nộp.",
        "image": "/images/guides/teacher/teacher-19-quizzes-desktop.webp",
        "caption": "Màn hình thật “Đề kiểm tra trực tuyến (Quiz)”.",
        "viewport": "Desktop",
        "details": [
          "① Nút Tạo đề thi",
          "② Thẻ đề và trạng thái READY",
          "③ Số câu, điểm và thời lượng",
          "④ Nút Giao cho lớp",
          "⑤ Link Phân tích kết quả"
        ]
      },
      {
        "number": 2,
        "title": "Nhập thông tin và chọn câu hỏi",
        "action": "Nhấn “+ Tạo đề thi”. Nhập Tên đề kiểm tra, Thời lượng chuẩn, Tổng điểm đề và Mô tả/hướng dẫn. Tích chọn câu hỏi đơn hoặc cả nhóm câu hỏi từ ngân hàng.",
        "image": "/images/guides/teacher/teacher-20-quiz-create-modal.webp",
        "caption": "Cửa sổ tạo đề: thông tin đề và danh sách câu hỏi lấy từ ngân hàng.",
        "viewport": "Desktop",
        "details": [
          "① Tên đề kiểm tra",
          "② Thời lượng chuẩn (1–300 phút)",
          "③ Tổng điểm đề",
          "④ Nhóm câu hỏi và câu hỏi đơn",
          "⑤ Bộ đếm “Đã chọn”"
        ]
      },
      {
        "number": 3,
        "title": "Sắp thứ tự, chia điểm và lưu đề",
        "action": "Sau khi tích chọn, nhập “Thứ tự” cho từng block/câu nếu cần. Nhập “Điểm” riêng hoặc để trống để hệ thống tự chia Tổng điểm đề cho số câu. Rà soát nội dung ngay trong danh sách rồi nhấn “Tạo đề thi”.",
        "image": "/images/guides/teacher/teacher-20-quiz-create-modal.webp",
        "caption": "Các ô Thứ tự và Điểm nằm cạnh từng câu/nhóm được chọn.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Nhóm câu hỏi được giữ thành một block liên tục",
          "Không có kéo-thả; thay đổi thứ tự bằng ô số",
          "Không có nút Preview riêng",
          "Sau khi lưu, đề ở trạng thái READY"
        ]
      },
      {
        "number": 4,
        "title": "Giao đề cho lớp học",
        "action": "Tại thẻ đề vừa tạo, nhấn “Giao cho lớp”. Chọn một lớp đang hoạt động, chọn mẫu cấu hình hoặc tự chỉnh Thời lượng làm bài, Số lần làm tối đa, Đảo câu hỏi và Đảo phương án.",
        "image": "/images/guides/teacher/teacher-19-quizzes-desktop.webp",
        "caption": "Nút “Giao cho lớp” nằm trên từng thẻ đề kiểm tra.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Preset tự điền cấu hình thường dùng",
          "Chỉ lớp ACTIVE của giáo viên xuất hiện",
          "Đề được kích hoạt cho lớp sau khi xác nhận"
        ]
      },
      {
        "number": 5,
        "title": "Chọn cách học sinh xem kết quả",
        "action": "Trong cửa sổ giao đề, chọn chính sách “Xem điểm thi”: ngay sau khi nộp, sau khi đóng đề hoặc giáo viên tự công bố. Với “Xem đáp án đúng”, chọn xem ngay, sau khi đóng đề hoặc không cho xem. Nhấn “Xác nhận giao đề”.",
        "image": "/images/guides/teacher/teacher-20-quiz-create-modal.webp",
        "caption": "Các chính sách kết quả được cấu hình khi giao đề cho lớp.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Điểm và đáp án là hai chính sách độc lập",
          "Mặc định preset FORMAL_TEST: giáo viên công bố điểm, không cho xem đáp án",
          "Có thể cộng thêm phút/lượt cho từng học sinh sau khi giao"
        ]
      },
      {
        "number": 6,
        "title": "Theo dõi và phân tích kết quả",
        "action": "Khi học sinh đã làm bài, mở “Phân tích” trên thẻ đề để xem tổng lượt làm, điểm trung bình, tỷ lệ đạt, phân bố điểm và hiệu suất theo câu hỏi.",
        "image": "/images/guides/teacher/teacher-21-quiz-analytics.webp",
        "caption": "Báo cáo thật về phổ điểm và hiệu suất từng câu hỏi.",
        "viewport": "Desktop",
        "details": [
          "Thống kê chỉ có ý nghĩa sau khi có lượt nộp",
          "Có thể xem các câu học sinh thường trả lời sai",
          "Không thay đổi nội dung snapshot của lượt thi đã bắt đầu"
        ]
      }
    ],
    "videos": [
      {
        "id": "RhUoT0Jllw0",
        "title": "Hướng dẫn kiểm tra trắc nghiệm - EasyConnect",
        "embed_url": "https://www.youtube-nocookie.com/embed/RhUoT0Jllw0",
        "watch_url": "https://www.youtube.com/watch?v=RhUoT0Jllw0&list=PLLZ5Zxejd6xE",
        "note": "Video gồm phần giáo viên tạo và giao đề, sau đó học sinh làm bài, nộp bài và nhận điểm."
      },
      {
        "id": "evpA0hbyDso",
        "title": "Xem phân tích kết quả kiểm tra - EasyConnect",
        "embed_url": "https://www.youtube-nocookie.com/embed/evpA0hbyDso",
        "watch_url": "https://www.youtube.com/watch?v=evpA0hbyDso&list=PLLZ5Zxejd6xE"
      }
    ],
    "roleLabel": "Giáo viên"
  },
  {
    "slug": "goi-dich-vu-va-cai-dat",
    "title": "Gói dịch vụ, Quota & Cài đặt kết nối",
    "description": "Kiểm tra hạn mức lớp học và học sinh, nâng cấp gói dịch vụ qua mã VietQR tự động và kết nối lưu trữ cá nhân.",
    "role": "giao-vien",
    "badge": "Cài đặt",
    "keywords": [
      "gói dịch vụ",
      "nâng cấp",
      "quota",
      "vietqr",
      "cài đặt",
      "hạn mức"
    ],
    "steps": [
      {
        "number": 1,
        "title": "Quản lý Gói dịch vụ & Hạn mức Quota",
        "action": "Vào mục \"Gói dịch vụ & Quota\" để kiểm tra gói cước hiện tại (Free, Standard, Pro), số lớp đang kích hoạt và hạn mức.",
        "image": "/images/guides/teacher/teacher-22-subscription-desktop.webp",
        "caption": "Trang quản lý gói dịch vụ và các gói nâng cấp",
        "viewport": "Desktop"
      },
      {
        "number": 2,
        "title": "Cài đặt tài khoản & Liên kết Google Drive",
        "action": "Mở mục \"Cài đặt & Kết nối\" để quản lý thông tin hồ sơ giáo viên, số điện thoại và tích hợp Google Drive lưu trữ đề bài.",
        "image": "/images/guides/teacher/teacher-23-settings-desktop.webp",
        "caption": "Không gian cấu hình hồ sơ và kết nối dịch vụ ngoài",
        "viewport": "Desktop"
      }
    ],
    "videos": [],
    "roleLabel": "Giáo viên"
  },
  {
    "slug": "bat-dau",
    "title": "Đăng nhập & Khám phá Góc học tập Học sinh",
    "description": "Đăng nhập tài khoản học sinh, quan sát bảng điều khiển góc học tập, xem lịch học tuần và thông báo mới.",
    "role": "hoc-sinh",
    "badge": "Cơ bản",
    "keywords": [
      "đăng nhập",
      "học sinh",
      "góc học tập",
      "dashboard",
      "lịch học"
    ],
    "steps": [
      {
        "number": 1,
        "title": "Đăng nhập tài khoản Học sinh",
        "action": "Nhập email và mật khẩu học sinh vào trang đăng nhập, sau đó nhấn nút \"Đăng nhập ngay\".",
        "image": "/images/guides/student/student-01-login-desktop.webp",
        "caption": "Trang đăng nhập dành cho học sinh EasyConnect",
        "viewport": "Desktop"
      },
      {
        "number": 2,
        "title": "Quan sát Góc học tập Tổng quan (Dashboard)",
        "action": "Sau khi đăng nhập, học sinh nhìn thấy số lớp học đã tham gia, lịch học tuần này, bài tập cần nộp và bài kiểm tra sắp tới.",
        "image": "/images/guides/student/student-02-dashboard-desktop.webp",
        "caption": "Góc học tập cá nhân với đầy đủ thông tin nhiệm vụ tuần",
        "viewport": "Desktop"
      },
      {
        "number": 3,
        "title": "Góc học tập trên Điện thoại di động",
        "action": "Giao diện mobile hiển thị lịch học dạng thẻ vuốt ngang tiện lợi, kèm nút \"Vào lớp\" ở thanh điều hướng dưới.",
        "image": "/images/guides/student/student-03-dashboard-mobile.webp",
        "caption": "Góc học tập học sinh tối ưu trên màn hình điện thoại",
        "viewport": "Mobile"
      }
    ],
    "videos": [
      {
        "id": "D50B1olqlis",
        "title": "Đăng nhập hệ thống EasyConnect",
        "embed_url": "https://www.youtube-nocookie.com/embed/D50B1olqlis",
        "watch_url": "https://www.youtube.com/watch?v=D50B1olqlis&list=PLLZ5Zxejd6xE"
      },
      {
        "id": "hNMRj4J2ydw",
        "title": "Làm quen với Góc học tập - EasyConnect",
        "embed_url": "https://www.youtube-nocookie.com/embed/hNMRj4J2ydw",
        "watch_url": "https://www.youtube.com/watch?v=hNMRj4J2ydw&list=PLLZ5Zxejd6xE"
      }
    ],
    "roleLabel": "Học sinh"
  },
  {
    "slug": "tham-gia-lop",
    "title": "Tham gia Lớp học bằng Mã mời (Class Code)",
    "description": "Nhập mã lớp gồm 6 ký tự do giáo viên cung cấp để gia nhập lớp học và nhận bài giảng tức thì.",
    "role": "hoc-sinh",
    "badge": "Lớp học",
    "keywords": [
      "mã lớp",
      "vào lớp",
      "tham gia lớp",
      "class code"
    ],
    "steps": [
      {
        "number": 1,
        "title": "Nhấn chọn \"Vào lớp\" trên máy tính",
        "action": "Nhấp vào nút \"Vào lớp\" trên thanh menu để mở màn hình nhập mã tham gia lớp học.",
        "image": "/images/guides/student/student-04-join-class-desktop.webp",
        "caption": "Màn hình nhập mã lớp học trên máy tính để bàn",
        "viewport": "Desktop"
      },
      {
        "number": 2,
        "title": "Nhập mã lớp trên Điện thoại di động",
        "action": "Nhập mã gồm 6 ký tự (ví dụ: ENG10A) vào ô nhập mã, sau đó nhấn \"Tham gia lớp\" để hoàn tất.",
        "image": "/images/guides/student/student-05-join-class-mobile.webp",
        "caption": "Ô nhập mã tham gia lớp học trên thiết bị di động",
        "viewport": "Mobile"
      }
    ],
    "videos": [],
    "roleLabel": "Học sinh"
  },
  {
    "slug": "khong-gian-lop-hoc",
    "title": "Xem Nội dung Lớp học, Bài giảng & Tài liệu",
    "description": "Truy cập không gian lớp học để xem bài đăng thông báo của thầy cô, tải tài liệu học tập và xem lộ trình.",
    "role": "hoc-sinh",
    "badge": "Lớp học",
    "keywords": [
      "không gian lớp",
      "bài giảng",
      "tài liệu",
      "bảng tin",
      "lộ trình"
    ],
    "steps": [
      {
        "number": 1,
        "title": "Vào không gian Chi tiết Lớp học",
        "action": "Nhấp vào thẻ lớp học trên Dashboard để vào xem bảng tin lớp, danh sách bài tập và tài liệu được chia sẻ.",
        "image": "/images/guides/student/student-06-class-detail-desktop.webp",
        "caption": "Không gian lớp học với bảng tin và tài liệu học tập",
        "viewport": "Desktop"
      },
      {
        "number": 2,
        "title": "Xem lớp học trên Điện thoại",
        "action": "Các nội dung bài đăng và bài tập được xếp theo thứ tự thời gian, dễ dàng bấm vào xem chi tiết.",
        "image": "/images/guides/student/student-07-class-detail-mobile.webp",
        "caption": "Không gian lớp học hiển thị tối ưu trên màn hình điện thoại",
        "viewport": "Mobile"
      }
    ],
    "videos": [
      {
        "id": "qMJxwPeC29M",
        "title": "Xem nội dung lớp học - EasyConnect",
        "embed_url": "https://www.youtube-nocookie.com/embed/qMJxwPeC29M",
        "watch_url": "https://www.youtube.com/watch?v=qMJxwPeC29M&list=PLLZ5Zxejd6xE"
      }
    ],
    "roleLabel": "Học sinh"
  },
  {
    "slug": "nop-bai-tap",
    "title": "Làm & Nộp bài tập về nhà trực tuyến",
    "description": "Xem yêu cầu bài tập của giáo viên, hạn nộp, tải bài nộp hoặc đính kèm câu trả lời và xem kết quả chấm.",
    "role": "hoc-sinh",
    "badge": "Bài tập",
    "keywords": [
      "nộp bài",
      "bài tập",
      "chấm điểm",
      "hạn nộp",
      "kết quả"
    ],
    "steps": [
      {
        "number": 1,
        "title": "Mở danh sách Bài tập cần nộp",
        "action": "Vào tab \"Bài tập\" trong lớp học hoặc nhấn \"Bài tập\" trên menu để xem hạn chót và trạng thái từng bài.",
        "image": "/images/guides/student/student-08-assignments-view.webp",
        "caption": "Danh sách bài tập được giao kèm trạng thái chưa nộp/đã nộp",
        "viewport": "Desktop"
      },
      {
        "number": 2,
        "title": "Nộp bài tập và xem xác nhận",
        "action": "Nhấn \"Nộp bài\", tải lên tệp bài làm của bạn hoặc nhập câu trả lời trực tiếp, sau đó nhấn \"Xác nhận nộp bài\".",
        "image": "/images/guides/student/student-09-assignment-submit.webp",
        "caption": "Biểu mẫu nộp bài tập và xem phản hồi của giáo viên",
        "viewport": "Desktop"
      }
    ],
    "videos": [
      {
        "id": "EqiRlvrdVMA",
        "title": "Xem bài tập và phản hồi - EasyConect",
        "embed_url": "https://www.youtube-nocookie.com/embed/EqiRlvrdVMA",
        "watch_url": "https://www.youtube.com/watch?v=EqiRlvrdVMA&list=PLLZ5Zxejd6xE",
        "note": "Video minh họa xem bài tập và phản hồi. Xem các bước nộp bài trong hướng dẫn bên dưới."
      }
    ],
    "roleLabel": "Học sinh"
  },
  {
    "slug": "lam-bai-kiem-tra",
    "title": "Làm bài kiểm tra trắc nghiệm (Authoritative Timer)",
    "description": "Tham gia làm bài kiểm tra trắc nghiệm với đồng hồ đếm ngược bảo mật, tự động lưu câu trả lời và nộp bài thi.",
    "role": "hoc-sinh",
    "badge": "Khảo thí",
    "keywords": [
      "thi trắc nghiệm",
      "kiểm tra",
      "quiz",
      "đồng hồ",
      "timer",
      "nộp bài thi"
    ],
    "steps": [
      {
        "number": 1,
        "title": "Mở màn hình Bài kiểm tra được giao",
        "action": "Nhấn vào bài kiểm tra trên Dashboard hoặc trong lớp học để đọc thể lệ, số câu hỏi và thời gian làm bài.",
        "image": "/images/guides/student/student-10-quiz-start.webp",
        "caption": "Màn hình chuẩn bị bài kiểm tra trắc nghiệm",
        "viewport": "Desktop"
      },
      {
        "number": 2,
        "title": "Làm bài trắc nghiệm với Đồng hồ đếm ngược",
        "action": "Chọn đáp án cho từng câu hỏi, hệ thống sẽ tự động lưu bài làm theo thời gian thực. Khi làm xong, nhấn nút \"Nộp bài thi\".",
        "image": "/images/guides/student/student-11-quiz-player.webp",
        "caption": "Giao diện làm bài thi trực tuyến với đồng hồ đếm ngược và gắn cờ câu hỏi",
        "viewport": "Desktop"
      }
    ],
    "videos": [
      {
        "id": "RhUoT0Jllw0",
        "title": "Hướng dẫn kiểm tra trắc nghiệm - EasyConnect",
        "embed_url": "https://www.youtube-nocookie.com/embed/RhUoT0Jllw0",
        "watch_url": "https://www.youtube.com/watch?v=RhUoT0Jllw0&list=PLLZ5Zxejd6xE",
        "note": "Video gồm phần giáo viên tạo và giao đề, sau đó học sinh làm bài, nộp bài và nhận điểm."
      }
    ],
    "roleLabel": "Học sinh"
  },
  {
    "slug": "chuyen-doi-khong-gian",
    "title": "Chuyển đổi Không gian Giáo viên / Học sinh & Tự kích hoạt Không gian giảng dạy",
    "description": "Hướng dẫn chuyển đổi linh hoạt hai chiều giữa Không gian Giáo viên và Không gian Học sinh trên cùng một tài khoản, cùng tính năng 1-Click tự kích hoạt không gian giảng dạy cá nhân.",
    "role": "hoc-sinh",
    "badge": "Không gian",
    "keywords": [
      "chuyển đổi không gian",
      "workspace switcher",
      "không gian giáo viên",
      "không gian học sinh",
      "kích hoạt giáo viên",
      "tài khoản"
    ],
    "intro": "EasyConnect hỗ trợ người dùng chuyển đổi linh hoạt giữa Không gian Giáo viên (quản lý lớp, học liệu, bài tập, đề thi) và Không gian Học sinh (học tập, làm bài, theo dõi tiến độ) trên cùng một tài khoản mà không cần đăng xuất.",
    "quick_flow": [
      "Xem nút Không gian trên Header",
      "Mở bảng chọn không gian",
      "Chuyển sang Học sinh hoặc Giáo viên",
      "Tự kích hoạt nếu chưa có quyền",
      "Chuyển đổi hai chiều tức thì"
    ],
    "notice": "Việc chuyển đổi không gian diễn ra trên cùng một phiên làm việc an toàn. Hệ thống áp dụng chính sách phân quyền nghiêm ngặt theo từng không gian: người dùng ở vai trò nào chỉ được truy cập dữ liệu được cấp phép tương ứng.",
    "steps": [
      {
        "number": 1,
        "title": "Nút chuyển đổi không gian trên Header",
        "action": "Quan sát góc trên bên phải thanh điều hướng, nút \"Không gian\" nằm giữa biểu tượng chuông thông báo và thông tin tài khoản của bạn.",
        "image": "/images/guides/workspace/01-header-switcher-teacher.webp",
        "caption": "Nút chuyển đổi không gian dạng viên thuốc (pill) gọn gàng, hiển thị vai trò hiện tại và mũi tên mở rộng.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Hiển thị rõ ràng vai trò đang hoạt động (\"Học sinh\" hoặc \"Giáo viên\").",
          "Thiết kế đồng nhất trên cả giao diện máy tính và thiết bị di động."
        ]
      },
      {
        "number": 2,
        "title": "Mở bảng chọn và chuyển sang Không gian học sinh",
        "action": "Nhấp vào nút \"Không gian\", chọn \"Không gian học sinh\" trong danh sách. Hệ thống sẽ lập tức chuyển ngữ cảnh sang Góc học tập của học sinh.",
        "image": "/images/guides/workspace/02-switch-to-student.webp",
        "caption": "Bảng chọn không gian với mô tả chi tiết quyền hạn và dấu kiểm màu xanh tại không gian đang mở.",
        "viewport": "Desktop",
        "details": [
          "Không gian hiện tại được đánh dấu bằng dấu tích xanh nổi bật.",
          "Chuyển đổi hoàn toàn tức thì trong 1 giây mà không cần nhập lại mật khẩu."
        ]
      },
      {
        "number": 3,
        "title": "Khám phá Góc học tập và Huy hiệu vai trò",
        "action": "Tại giao diện Góc học tập học sinh, xem các lớp học đã tham gia, bài tập cần nộp và tài liệu mới. Banner chào mừng hiển thị huy hiệu \"🎓 Đang ở: Học sinh\".",
        "image": "/images/guides/workspace/03-student-dashboard-overview.webp",
        "caption": "Dashboard học sinh với huy hiệu vai trò và thẻ hành động nhanh chuyển đổi không gian.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Huy hiệu giúp bạn luôn nhận biết rõ không gian mình đang tương tác.",
          "Bố cục bảng điều khiển, nhiệm vụ tuần và điểm số của học sinh được giữ nguyên vẹn."
        ]
      },
      {
        "number": 4,
        "title": "Học sinh tự kích hoạt Không gian giáo viên (1-Click)",
        "action": "Nếu tài khoản chưa có quyền giáo viên, nhấp vào nút \"Kích hoạt không gian giáo viên\" trên bảng chọn hoặc ngay trên thẻ hành động nhanh ở banner.",
        "image": "/images/guides/workspace/04-student-activate-teacher.webp",
        "caption": "Nút kích hoạt không gian giáo viên 1-click tự động cấp quyền và thiết lập không gian cá nhân.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Không cần chờ quản trị viên phê duyệt, học sinh có thể tự bắt đầu giảng dạy hoặc tạo lớp thử nghiệm ngay.",
          "Hệ thống tự động kích hoạt gói dịch vụ FREE mặc định kèm theo không gian cá nhân."
        ]
      },
      {
        "number": 5,
        "title": "Bắt đầu sử dụng Không gian giảng dạy",
        "action": "Sau khi kích hoạt, bạn được chuyển thẳng tới Bảng điều khiển Giáo viên. Tại đây, bạn có thể tạo lớp học mới, soạn bài giảng, tạo bài tập và tổ chức thi trắc nghiệm.",
        "image": "/images/guides/workspace/05-land-teacher-dashboard.webp",
        "caption": "Bảng điều khiển giáo viên với đầy đủ chức năng quản lý lớp và học liệu được mở khóa.",
        "viewport": "Desktop",
        "details": [
          "Hệ thống ghi nhận thông báo chào mừng và hướng dẫn bắt đầu.",
          "Quyền quản trị lớp học được bảo vệ độc lập và an toàn."
        ]
      },
      {
        "number": 6,
        "title": "Chuyển đổi linh hoạt hai chiều mọi lúc",
        "action": "Khi muốn quay lại việc học, chỉ cần mở lại nút \"Không gian\" trên header và bấm chọn \"Không gian học sinh\" để quay lại tức thì.",
        "image": "/images/guides/workspace/06-switch-back-and-summary.webp",
        "caption": "Chuyển đổi hai chiều trơn tru và bảo mật tuyệt đối trên cùng một tài khoản EasyConnect.",
        "viewport": "Desktop & Mobile",
        "details": [
          "Dữ liệu bài làm của học sinh và tài liệu của giáo viên được lưu trữ độc lập.",
          "Khi đăng xuất, mọi phiên không gian đều được đóng an toàn."
        ]
      }
    ],
    "notes": [
      "Bảo mật tuyệt đối: Mọi phiên làm việc sử dụng định danh ULID bảo mật, không để lộ ID số tự tăng nội bộ.",
      "Cách ly dữ liệu: Khi ở không gian nào, bạn chỉ có quyền truy cập dữ liệu của không gian đó, không gây nhầm lẫn điểm số hay bài tập.",
      "Tiện lợi tối đa: Không cần đăng xuất, không cần nhớ nhiều tài khoản khác nhau.",
      "Tự chủ học tập: Cho phép học sinh thử sức làm giáo viên hoặc trợ giảng thông qua cơ chế tự kích hoạt không gian cá nhân."
    ],
    "videos": [
      {
        "id": "dUNUunD2jG0",
        "title": "Hướng dẫn chuyển đổi vai trò giáo viên - học sinh - EasyConnect",
        "embed_url": "https://www.youtube-nocookie.com/embed/dUNUunD2jG0",
        "watch_url": "https://www.youtube.com/watch?v=dUNUunD2jG0"
      }
    ],
    "roleLabel": "Học sinh"
  }
]
