use super::active_class_count;
use crate::app::AppState;
use crate::error::AppResult;
use crate::modules::auth::AuthContext;
use crate::shared::ApiResponse;
use axum::Json;
use axum::extract::State;
use axum::http::header::CACHE_CONTROL;
use axum::response::IntoResponse;
use chrono::{DateTime, Datelike, Duration, FixedOffset, NaiveDate, NaiveTime, TimeZone, Utc};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::{FromRow, MySql, QueryBuilder};
use std::collections::{BTreeMap, HashSet};

const VIETNAM_OFFSET_SECONDS: i32 = 7 * 3600;
const MAX_UPCOMING_LESSONS: usize = 8;

#[derive(Debug, Serialize)]
struct TeacherStatsDto {
    active_classes: i64,
    owned_active_classes: i64,
    max_active_classes: Option<i64>,
    total_students: i64,
    unique_students: i64,
    pending_submissions: i64,
    pending_join_requests: i64,
    total_quizzes: i64,
    total_assignments: i64,
}

#[derive(Debug, Serialize)]
struct QuotaDto {
    package_code: String,
    package_name: String,
    active_classes_count: i64,
    max_active_classes: Option<i64>,
    percent: i64,
}

#[derive(Debug, Serialize)]
struct DashboardClassDto {
    public_id: String,
    name: String,
    class_code: String,
    subject: Option<String>,
    grade: Option<String>,
    school_year: Option<String>,
    status: String,
    member_role: String,
    is_owner: bool,
    owner_name: String,
    has_cover: bool,
    students_count: i64,
    assignments_count: i64,
    schedule_summary: Vec<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct UpcomingLessonDto {
    class_public_id: String,
    class_name: String,
    schedule_public_id: String,
    day_of_week: i8,
    date: String,
    start_time: String,
    end_time: String,
    starts_at: String,
    ends_at: String,
    room: Option<String>,
    note: Option<String>,
    status: &'static str,
    days_until: i64,
}

#[derive(Debug, Serialize, FromRow)]
struct RecentQuizDto {
    public_id: String,
    quiz_title: String,
    class_public_id: String,
    class_name: String,
    duration_minutes: Option<u32>,
    close_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, FromRow)]
struct RecentActivityDto {
    action: String,
    created_at: Option<DateTime<Utc>>,
}

#[derive(FromRow)]
struct AccessibleClassRow {
    id: u64,
    public_id: String,
    name: String,
    class_code: String,
    subject: Option<String>,
    grade: Option<String>,
    school_year: Option<String>,
    status: String,
    member_role: String,
    is_owner: bool,
    owner_name: String,
    has_cover: bool,
    students_count: i64,
    assignments_count: i64,
}

#[derive(FromRow)]
struct ScheduleRow {
    class_id: u64,
    public_id: String,
    day_of_week: i8,
    start_time: String,
    end_time: String,
    room: Option<String>,
    note: Option<String>,
    specific_date: Option<NaiveDate>,
}

#[derive(FromRow)]
struct PackageRow {
    code: String,
    name: String,
    max_active_classes: Option<u32>,
}

#[derive(FromRow)]
struct StudentSummaryRow {
    total_students: i64,
    unique_students: i64,
}

fn vietnam_offset() -> FixedOffset {
    FixedOffset::east_opt(VIETNAM_OFFSET_SECONDS)
        .unwrap_or_else(|| *Utc::now().fixed_offset().offset())
}

fn compute_quota_percent(active_count: i64, max_active: Option<i64>) -> i64 {
    match max_active {
        None => 100,
        Some(limit) if limit <= 0 => 100,
        Some(limit) => ((active_count * 100 + limit / 2) / limit).clamp(0, 100),
    }
}

fn format_schedule_badge(day_of_week: i8, specific_date: Option<NaiveDate>) -> String {
    if let Some(date) = specific_date {
        date.format("%d/%m").to_string()
    } else if day_of_week == 8 {
        "CN".to_string()
    } else {
        format!("T{day_of_week}")
    }
}

fn build_schedule_summary(schedules: &[&ScheduleRow]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut summary = Vec::new();
    for schedule in schedules {
        let label = format_schedule_badge(schedule.day_of_week, schedule.specific_date);
        if seen.insert(label.clone()) {
            summary.push(label);
        }
    }
    summary
}

fn compute_upcoming_lessons(
    classes: &[(u64, &str, &str)],
    schedules_by_class: &BTreeMap<u64, Vec<&ScheduleRow>>,
    now: DateTime<FixedOffset>,
) -> Vec<UpcomingLessonDto> {
    let tz = *now.offset();
    let end_dt = now + Duration::days(7);
    let today = now.date_naive();
    let mut lessons: Vec<(DateTime<FixedOffset>, UpcomingLessonDto)> = Vec::new();

    for &(class_id, class_public_id, class_name) in classes {
        let Some(schedules) = schedules_by_class.get(&class_id) else {
            continue;
        };
        for schedule in schedules {
            let Ok(start_t) = NaiveTime::parse_from_str(&schedule.start_time, "%H:%M") else {
                continue;
            };
            let Ok(end_t) = NaiveTime::parse_from_str(&schedule.end_time, "%H:%M") else {
                continue;
            };
            for day_offset in 0..=7 {
                let day = today + Duration::days(day_offset);
                let matches = match schedule.specific_date {
                    Some(specific) => day == specific,
                    None => {
                        (day.weekday().num_days_from_monday() as i8 + 2) == schedule.day_of_week
                    }
                };
                if !matches {
                    continue;
                }
                let Some(starts_at) = tz.from_local_datetime(&day.and_time(start_t)).single()
                else {
                    continue;
                };
                let Some(ends_at) = tz.from_local_datetime(&day.and_time(end_t)).single() else {
                    continue;
                };
                if ends_at <= now || starts_at > end_dt {
                    continue;
                }
                let days_until = (day - today).num_days();
                let status = if starts_at <= now {
                    "ongoing"
                } else if days_until == 0 {
                    "today"
                } else {
                    "upcoming"
                };
                lessons.push((
                    starts_at,
                    UpcomingLessonDto {
                        class_public_id: class_public_id.to_string(),
                        class_name: class_name.to_string(),
                        schedule_public_id: schedule.public_id.clone(),
                        day_of_week: (day.weekday().num_days_from_monday() as i8) + 2,
                        date: day.format("%Y-%m-%d").to_string(),
                        start_time: schedule.start_time.clone(),
                        end_time: schedule.end_time.clone(),
                        starts_at: starts_at.to_rfc3339(),
                        ends_at: ends_at.to_rfc3339(),
                        room: schedule.room.clone(),
                        note: schedule.note.clone(),
                        status,
                        days_until,
                    },
                ));
            }
        }
    }

    lessons.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.class_name.cmp(&b.1.class_name))
            .then_with(|| a.1.schedule_public_id.cmp(&b.1.schedule_public_id))
    });
    lessons
        .into_iter()
        .take(MAX_UPCOMING_LESSONS)
        .map(|(_, item)| item)
        .collect()
}

fn push_id_list<'a>(qb: &mut QueryBuilder<'a, MySql>, ids: &'a [u64]) {
    let mut sep = qb.separated(", ");
    for id in ids {
        sep.push_bind(*id);
    }
}

pub async fn unified_dashboard(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<impl IntoResponse> {
    let role = auth
        .active_workspace_role
        .as_deref()
        .unwrap_or("student")
        .to_ascii_lowercase();

    if role == "teacher" {
        let payload = build_teacher_dashboard(&state, &auth).await?;
        return Ok((
            [(CACHE_CONTROL, "private, no-store")],
            Json(ApiResponse::ok(payload)),
        ));
    }

    let enrolled_classes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM class_members cm JOIN classes c ON c.id = cm.class_id
         WHERE cm.user_id = ? AND cm.role = 'STUDENT' AND cm.status = 'ACTIVE' AND c.status = 'ACTIVE'",
    )
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;
    let completed_quizzes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM quiz_attempts WHERE student_id = ? AND status IN ('SUBMITTED', 'GRADED', 'EXPIRED_SUBMITTED')",
    )
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;
    let submitted_assignments: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM submissions WHERE student_id = ? AND deleted_at IS NULL",
    )
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;

    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(json!({
            "role": "student",
            "standalone": true,
            "stats": {
                "enrolled_classes": enrolled_classes,
                "completed_quizzes": completed_quizzes,
                "submitted_assignments": submitted_assignments
            }
        }))),
    ))
}

async fn build_teacher_dashboard(state: &AppState, auth: &AuthContext) -> AppResult<Value> {
    let mut conn = state.db.acquire().await?;
    let owned_active_classes = active_class_count(&mut conn, auth.user_id).await?;
    drop(conn);

    let active_pkg = sqlx::query_as::<_, PackageRow>(
        "SELECT p.code, p.name, p.max_active_classes
         FROM easyconnect_subscriptions s
         JOIN easyconnect_packages p ON p.id = s.package_id
         WHERE s.user_id = ? AND s.status = 'ACTIVE' AND (s.expires_at IS NULL OR s.expires_at > NOW())
         ORDER BY s.id DESC LIMIT 1",
    )
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?;

    let (package_code, package_name, max_active_classes) = match active_pkg {
        Some(pkg) => (pkg.code, pkg.name, pkg.max_active_classes.map(i64::from)),
        None => ("FREE".to_string(), "Miễn phí".to_string(), Some(2)),
    };

    let accessible_classes = sqlx::query_as::<_, AccessibleClassRow>(
        "SELECT c.id, c.public_id, c.name, c.class_code, c.subject, c.grade, c.school_year,
                c.status,
                COALESCE(cm.role, IF(c.owner_teacher_id = ?, 'OWNER', 'TEACHER')) AS member_role,
                (c.owner_teacher_id = ?) AS is_owner,
                COALESCE(owner_u.name, 'Khác') AS owner_name,
                (c.cover_image IS NOT NULL AND c.cover_image <> '') AS has_cover,
                (SELECT COUNT(*) FROM class_members sm
                 WHERE sm.class_id = c.id AND sm.role = 'STUDENT' AND sm.status = 'ACTIVE') AS students_count,
                (SELECT COUNT(*) FROM assignment_publications ap
                 WHERE ap.class_id = c.id) AS assignments_count
         FROM classes c
         LEFT JOIN users owner_u ON owner_u.id = c.owner_teacher_id
         LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE'
         WHERE c.status = 'ACTIVE'
           AND (c.owner_teacher_id = ? OR (cm.id IS NOT NULL AND cm.role IN ('OWNER', 'TEACHER', 'ASSISTANT')))
           AND (? IS NULL OR c.workspace_id = ? OR c.workspace_id IS NULL)
         ORDER BY c.id DESC",
    )
    .bind(auth.user_id)
    .bind(auth.user_id)
    .bind(auth.user_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(auth.active_workspace_id)
    .fetch_all(&state.db)
    .await?;

    let active_classes = accessible_classes.len() as i64;
    let class_ids: Vec<u64> = accessible_classes.iter().map(|c| c.id).collect();

    let total_quizzes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM quizzes
         WHERE owner_teacher_id = ? AND (? IS NULL OR workspace_id = ? OR workspace_id IS NULL)",
    )
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(auth.active_workspace_id)
    .fetch_one(&state.db)
    .await?;

    let total_assignments: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM assignments WHERE owner_teacher_id = ?")
            .bind(auth.user_id)
            .fetch_one(&state.db)
            .await?;

    let (
        total_students,
        unique_students,
        pending_submissions,
        pending_join_requests,
        schedules,
        recent_quizzes,
    ) = if class_ids.is_empty() {
        (0, 0, 0, 0, Vec::new(), Vec::new())
    } else {
        let mut student_qb = QueryBuilder::<MySql>::new(
            "SELECT COUNT(*) AS total_students, COUNT(DISTINCT user_id) AS unique_students
             FROM class_members WHERE class_id IN (",
        );
        push_id_list(&mut student_qb, &class_ids);
        student_qb.push(") AND role = 'STUDENT' AND status = 'ACTIVE'");
        let student_summary: StudentSummaryRow =
            student_qb.build_query_as().fetch_one(&state.db).await?;

        let mut sub_qb = QueryBuilder::<MySql>::new(
            "SELECT COUNT(*) FROM submissions s
             JOIN assignment_publications ap ON ap.id = s.assignment_publication_id
             WHERE ap.class_id IN (",
        );
        push_id_list(&mut sub_qb, &class_ids);
        sub_qb.push(") AND s.status IN ('SUBMITTED', 'LATE') AND s.deleted_at IS NULL");
        let pending_subs: i64 = sub_qb.build_query_scalar().fetch_one(&state.db).await?;

        let mut jr_qb = QueryBuilder::<MySql>::new(
            "SELECT (SELECT COUNT(*) FROM class_join_requests cjr WHERE cjr.class_id IN (",
        );
        push_id_list(&mut jr_qb, &class_ids);
        jr_qb.push(
            ") AND cjr.status = 'PENDING') + (SELECT COUNT(*) FROM class_members cm WHERE cm.class_id IN (",
        );
        push_id_list(&mut jr_qb, &class_ids);
        jr_qb.push(
            ") AND cm.role = 'STUDENT' AND cm.status = 'PENDING' AND NOT EXISTS (
                SELECT 1 FROM class_join_requests r
                WHERE r.class_id = cm.class_id AND r.user_id = cm.user_id AND r.status = 'PENDING'
            ))",
        );
        let pending_jr: i64 = jr_qb.build_query_scalar().fetch_one(&state.db).await?;

        let mut sched_qb = QueryBuilder::<MySql>::new(
            "SELECT class_id, public_id, day_of_week,
                    TIME_FORMAT(start_time, '%H:%i') AS start_time,
                    TIME_FORMAT(end_time, '%H:%i') AS end_time,
                    room, note, specific_date
             FROM class_schedules WHERE class_id IN (",
        );
        push_id_list(&mut sched_qb, &class_ids);
        sched_qb.push(
            ") AND status = 'ACTIVE' ORDER BY day_of_week, start_time, specific_date, public_id",
        );
        let sched_rows: Vec<ScheduleRow> = sched_qb.build_query_as().fetch_all(&state.db).await?;

        let mut quiz_qb = QueryBuilder::<MySql>::new(
            "SELECT qa.public_id, q.title AS quiz_title, c.public_id AS class_public_id,
                    c.name AS class_name, qa.duration_minutes, qa.close_at
             FROM quiz_assignments qa
             JOIN quizzes q ON q.id = qa.quiz_id
             JOIN classes c ON c.id = qa.class_id
             WHERE qa.class_id IN (",
        );
        push_id_list(&mut quiz_qb, &class_ids);
        quiz_qb.push(") AND qa.status IN ('PUBLISHED', 'ACTIVE') ORDER BY qa.id DESC LIMIT 5");
        let quiz_rows: Vec<RecentQuizDto> = quiz_qb.build_query_as().fetch_all(&state.db).await?;

        (
            student_summary.total_students,
            student_summary.unique_students,
            pending_subs,
            pending_jr,
            sched_rows,
            quiz_rows,
        )
    };

    let recent_activities = sqlx::query_as::<_, RecentActivityDto>(
        "SELECT action, created_at FROM audit_logs
         WHERE user_id = ?
         ORDER BY id DESC LIMIT 6",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;

    let mut schedules_by_class: BTreeMap<u64, Vec<&ScheduleRow>> = BTreeMap::new();
    for sched in &schedules {
        schedules_by_class
            .entry(sched.class_id)
            .or_default()
            .push(sched);
    }

    let class_refs: Vec<(u64, &str, &str)> = accessible_classes
        .iter()
        .map(|c| (c.id, c.public_id.as_str(), c.name.as_str()))
        .collect();
    let now_vn = Utc::now().with_timezone(&vietnam_offset());
    let upcoming_lessons = compute_upcoming_lessons(&class_refs, &schedules_by_class, now_vn);

    let classes: Vec<DashboardClassDto> = accessible_classes
        .into_iter()
        .map(|c| {
            let summary = schedules_by_class
                .get(&c.id)
                .map(|rows| build_schedule_summary(rows))
                .unwrap_or_default();
            DashboardClassDto {
                public_id: c.public_id,
                name: c.name,
                class_code: c.class_code,
                subject: c.subject,
                grade: c.grade,
                school_year: c.school_year,
                status: c.status,
                member_role: c.member_role,
                is_owner: c.is_owner,
                owner_name: c.owner_name,
                has_cover: c.has_cover,
                students_count: c.students_count,
                assignments_count: c.assignments_count,
                schedule_summary: summary,
            }
        })
        .collect();

    let quota = QuotaDto {
        package_code,
        package_name,
        active_classes_count: owned_active_classes,
        max_active_classes,
        percent: compute_quota_percent(owned_active_classes, max_active_classes),
    };

    let stats = TeacherStatsDto {
        active_classes,
        owned_active_classes,
        max_active_classes,
        total_students,
        unique_students,
        pending_submissions,
        pending_join_requests,
        total_quizzes,
        total_assignments,
    };

    Ok(json!({
        "role": "teacher",
        "standalone": true,
        "stats": stats,
        "quota": quota,
        "classes": classes,
        "upcoming_lessons": upcoming_lessons,
        "recent_quizzes": recent_quizzes,
        "recent_activities": recent_activities
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quota_percent_handles_normal_and_unlimited() {
        assert_eq!(compute_quota_percent(2, Some(3)), 67);
        assert_eq!(compute_quota_percent(0, Some(2)), 0);
        assert_eq!(compute_quota_percent(5, Some(3)), 100);
        assert_eq!(compute_quota_percent(10, None), 100);
        assert_eq!(compute_quota_percent(1, Some(0)), 100);
    }

    #[test]
    fn upcoming_lessons_filters_and_sorts_seven_days() {
        let tz = vietnam_offset();
        // 2026-11-28 is Saturday (day_of_week = 7 in EasyConnect: Mon=2..Sat=7, Sun=8)
        let Some(now_dt) = NaiveDate::from_ymd_opt(2026, 11, 28)
            .and_then(|d| d.and_hms_opt(10, 0, 0))
            .and_then(|dt| tz.from_local_datetime(&dt).single())
        else {
            panic!("valid test datetime");
        };

        let s_past = ScheduleRow {
            class_id: 1,
            public_id: "01PAST00000000000000000001".into(),
            day_of_week: 7,
            start_time: "07:00".into(),
            end_time: "09:00".into(),
            room: None,
            note: None,
            specific_date: None,
        };
        let s_ongoing = ScheduleRow {
            class_id: 1,
            public_id: "01ONGO00000000000000000002".into(),
            day_of_week: 7,
            start_time: "09:30".into(),
            end_time: "11:00".into(),
            room: Some("P201".into()),
            note: None,
            specific_date: None,
        };
        let s_sunday = ScheduleRow {
            class_id: 2,
            public_id: "01SUN000000000000000000003".into(),
            day_of_week: 8,
            start_time: "14:00".into(),
            end_time: "15:30".into(),
            room: Some("Online".into()),
            note: None,
            specific_date: None,
        };
        let s_specific = ScheduleRow {
            class_id: 2,
            public_id: "01SPEC00000000000000000004".into(),
            day_of_week: 2,
            start_time: "18:00".into(),
            end_time: "19:30".into(),
            room: None,
            note: None,
            specific_date: NaiveDate::from_ymd_opt(2026, 11, 30),
        };

        let mut map: BTreeMap<u64, Vec<&ScheduleRow>> = BTreeMap::new();
        map.insert(1, vec![&s_past, &s_ongoing]);
        map.insert(2, vec![&s_sunday, &s_specific]);

        let classes = vec![
            (1, "01CLASS0000000000000000001", "Toán 12A1"),
            (2, "01CLASS0000000000000000002", "Văn 11A2"),
        ];

        let lessons = compute_upcoming_lessons(&classes, &map, now_dt);
        // Should include: Saturday ongoing (Nov 28 09:30), Sunday (Nov 29 14:00),
        // Monday specific (Nov 30 18:00), next Saturday (Dec 5 07:00 & 09:30)
        assert_eq!(lessons.len(), 5);
        assert_eq!(lessons[0].schedule_public_id, "01ONGO00000000000000000002");
        assert_eq!(lessons[0].status, "ongoing");
        assert_eq!(lessons[0].days_until, 0);
        assert_eq!(lessons[1].schedule_public_id, "01SUN000000000000000000003");
        assert_eq!(lessons[1].day_of_week, 8);
        assert_eq!(lessons[1].status, "upcoming");
        assert_eq!(lessons[1].days_until, 1);
        assert_eq!(lessons[2].schedule_public_id, "01SPEC00000000000000000004");
        assert_eq!(lessons[2].date, "2026-11-30");
    }

    #[test]
    fn schedule_summary_deduplicates_days() {
        let s1 = ScheduleRow {
            class_id: 1,
            public_id: "1".into(),
            day_of_week: 2,
            start_time: "08:00".into(),
            end_time: "09:00".into(),
            room: None,
            note: None,
            specific_date: None,
        };
        let s2 = ScheduleRow {
            class_id: 1,
            public_id: "2".into(),
            day_of_week: 2,
            start_time: "14:00".into(),
            end_time: "15:00".into(),
            room: None,
            note: None,
            specific_date: None,
        };
        let s3 = ScheduleRow {
            class_id: 1,
            public_id: "3".into(),
            day_of_week: 8,
            start_time: "09:00".into(),
            end_time: "10:00".into(),
            room: None,
            note: None,
            specific_date: None,
        };
        assert_eq!(
            build_schedule_summary(&[&s1, &s2, &s3]),
            vec!["T2".to_string(), "CN".to_string()]
        );
    }
}
