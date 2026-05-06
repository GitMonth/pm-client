use rusqlite::{Connection, params, Result as SqliteResult};
use chrono::Utc;
use log::info;
use std::path::Path;
use crate::models::*;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new(db_path: &Path) -> SqliteResult<Self> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        info!("数据库路径: {}", db_path.display());
        let conn = Connection::open(db_path)?;
        // 启用外键约束
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        let db = Database { conn };
        db.init_tables()?;
        Ok(db)
    }

    fn init_tables(&self) -> SqliteResult<()> {
        info!("初始化数据库表...");

        self.conn.execute_batch(r#"
            CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT,
                status TEXT NOT NULL DEFAULT 'active',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS members (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                name TEXT NOT NULL,
                email TEXT,
                role TEXT NOT NULL,
                avatar_color TEXT NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS sprints (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                name TEXT NOT NULL,
                goal TEXT,
                status TEXT NOT NULL,
                start_date TEXT,
                end_date TEXT,
                created_at TEXT NOT NULL,
                FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS tasks (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                parent_id TEXT,
                sprint_id TEXT,
                title TEXT NOT NULL,
                description TEXT,
                task_type TEXT NOT NULL DEFAULT 'task',
                status TEXT NOT NULL DEFAULT 'todo',
                priority TEXT NOT NULL DEFAULT 'medium',
                assignee_id TEXT,
                due_date TEXT,
                tags TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
                FOREIGN KEY (sprint_id) REFERENCES sprints(id) ON DELETE SET NULL,
                FOREIGN KEY (assignee_id) REFERENCES members(id) ON DELETE SET NULL
            );

            CREATE TABLE IF NOT EXISTS comments (
                id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL,
                author_id TEXT,
                content TEXT NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE,
                FOREIGN KEY (author_id) REFERENCES members(id) ON DELETE SET NULL
            );

            CREATE INDEX IF NOT EXISTS idx_tasks_project ON tasks(project_id);
            CREATE INDEX IF NOT EXISTS idx_tasks_sprint ON tasks(sprint_id);
            CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks(status);
            CREATE INDEX IF NOT EXISTS idx_tasks_parent ON tasks(parent_id);
            CREATE INDEX IF NOT EXISTS idx_tasks_assignee ON tasks(assignee_id);
            CREATE INDEX IF NOT EXISTS idx_tasks_type ON tasks(task_type);
            CREATE INDEX IF NOT EXISTS idx_sprints_project ON sprints(project_id);
            CREATE INDEX IF NOT EXISTS idx_members_project ON members(project_id);
            CREATE INDEX IF NOT EXISTS idx_comments_task ON comments(task_id);
        "#)?;

        info!("数据库表初始化完成");
        Ok(())
    }

    // ==================== Project operations ====================

    pub fn get_all_projects(&self) -> SqliteResult<Vec<Project>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, description, status, created_at, updated_at FROM projects ORDER BY created_at DESC"
        )?;
        let projects = stmt.query_map([], |row| {
            let status_str: String = row.get(3)?;
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                status: status_str.parse().unwrap_or(ProjectStatus::Active),
                created_at: row.get::<_, String>(4)?.parse().unwrap_or_else(|_| Utc::now()),
                updated_at: row.get::<_, String>(5)?.parse().unwrap_or_else(|_| Utc::now()),
            })
        })?.filter_map(|r| r.ok()).collect();
        Ok(projects)
    }

    pub fn get_project(&self, id: &str) -> SqliteResult<Option<Project>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, description, status, created_at, updated_at FROM projects WHERE id = ?"
        )?;
        let mut rows = stmt.query(params![id])?;
        if let Some(row) = rows.next()? {
            let status_str: String = row.get(3)?;
            Ok(Some(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                status: status_str.parse().unwrap_or(ProjectStatus::Active),
                created_at: row.get::<_, String>(4)?.parse().unwrap_or_else(|_| Utc::now()),
                updated_at: row.get::<_, String>(5)?.parse().unwrap_or_else(|_| Utc::now()),
            }))
        } else {
            Ok(None)
        }
    }

    pub fn create_project(&self, req: &CreateProjectRequest) -> SqliteResult<Project> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now();
        self.conn.execute(
            "INSERT INTO projects (id, name, description, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
            params![id, req.name, req.description, ProjectStatus::Active.to_string(), now.to_rfc3339(), now.to_rfc3339()]
        )?;
        Ok(Project {
            id,
            name: req.name.clone(),
            description: req.description.clone(),
            status: ProjectStatus::Active,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn update_project(&self, req: &UpdateProjectRequest) -> SqliteResult<Project> {
        let now = Utc::now();
        let status = req.status.clone().unwrap_or(ProjectStatus::Active);
        self.conn.execute(
            "UPDATE projects SET name = ?, description = ?, status = ?, updated_at = ? WHERE id = ?",
            params![req.name, req.description, status.to_string(), now.to_rfc3339(), req.id]
        )?;
        self.get_project(&req.id)?.ok_or_else(|| rusqlite::Error::QueryReturnedNoRows)
    }

    pub fn delete_project(&self, id: &str) -> SqliteResult<()> {
        self.conn.execute("DELETE FROM projects WHERE id = ?", params![id])?;
        Ok(())
    }

    // ==================== Member operations ====================

    pub fn get_all_members(&self) -> SqliteResult<Vec<Member>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, name, email, role, avatar_color, created_at FROM members ORDER BY name"
        )?;
        let members = stmt.query_map([], |row| {
            let role_str: String = row.get(4)?;
            Ok(Member {
                id: row.get(0)?,
                project_id: row.get(1)?,
                name: row.get(2)?,
                email: row.get(3)?,
                role: role_str.parse().unwrap_or(MemberRole::Member),
                avatar_color: row.get(5)?,
                created_at: row.get::<_, String>(6)?.parse().unwrap_or_else(|_| Utc::now()),
            })
        })?.filter_map(|r| r.ok()).collect();
        Ok(members)
    }

    pub fn get_members_by_project(&self, project_id: &str) -> SqliteResult<Vec<Member>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, name, email, role, avatar_color, created_at FROM members WHERE project_id = ? ORDER BY name"
        )?;
        let members = stmt.query_map(params![project_id], |row| {
            let role_str: String = row.get(4)?;
            Ok(Member {
                id: row.get(0)?,
                project_id: row.get(1)?,
                name: row.get(2)?,
                email: row.get(3)?,
                role: role_str.parse().unwrap_or(MemberRole::Member),
                avatar_color: row.get(5)?,
                created_at: row.get::<_, String>(6)?.parse().unwrap_or_else(|_| Utc::now()),
            })
        })?.filter_map(|r| r.ok()).collect();
        Ok(members)
    }

    pub fn get_member(&self, id: &str) -> SqliteResult<Option<Member>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, name, email, role, avatar_color, created_at FROM members WHERE id = ?"
        )?;
        let mut rows = stmt.query(params![id])?;
        if let Some(row) = rows.next()? {
            let role_str: String = row.get(4)?;
            Ok(Some(Member {
                id: row.get(0)?,
                project_id: row.get(1)?,
                name: row.get(2)?,
                email: row.get(3)?,
                role: role_str.parse().unwrap_or(MemberRole::Member),
                avatar_color: row.get(5)?,
                created_at: row.get::<_, String>(6)?.parse().unwrap_or_else(|_| Utc::now()),
            }))
        } else {
            Ok(None)
        }
    }

    pub fn create_member(&self, req: &CreateMemberRequest) -> SqliteResult<Member> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now();
        let colors = ["#E74C3C", "#3498DB", "#2ECC71", "#F39C12", "#9B59B6", "#1ABC9C", "#E91E63"];
        let avatar_color = colors[rand_index(colors.len())].to_string();
        self.conn.execute(
            "INSERT INTO members (id, project_id, name, email, role, avatar_color, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![id, req.project_id, req.name, req.email, req.role.to_string(), avatar_color, now.to_rfc3339()]
        )?;
        Ok(Member {
            id,
            project_id: req.project_id.clone(),
            name: req.name.clone(),
            email: req.email.clone(),
            role: req.role.clone(),
            avatar_color,
            created_at: now,
        })
    }

    pub fn update_member(&self, req: &UpdateMemberRequest) -> SqliteResult<Member> {
        self.conn.execute(
            "UPDATE members SET name = ?, email = ?, role = ? WHERE id = ?",
            params![req.name, req.email, req.role.to_string(), req.id]
        )?;
        self.get_member(&req.id)?.ok_or_else(|| rusqlite::Error::QueryReturnedNoRows)
    }

    pub fn delete_member(&self, id: &str) -> SqliteResult<()> {
        self.conn.execute("DELETE FROM members WHERE id = ?", params![id])?;
        Ok(())
    }

    // ==================== Task operations ====================

    fn map_task_row(&self, row: &rusqlite::Row) -> SqliteResult<Task> {
        let status_str: String = row.get(6)?;
        let priority_str: String = row.get(7)?;
        let task_type_str: String = row.get(5)?;
        Ok(Task {
            id: row.get(0)?,
            project_id: row.get(1)?,
            parent_id: row.get(2)?,
            sprint_id: row.get(3)?,
            title: row.get(4)?,
            task_type: task_type_str.parse().unwrap_or(TaskType::Task),
            status: status_str.parse().unwrap_or(TaskStatus::Todo),
            priority: priority_str.parse().unwrap_or(TaskPriority::Medium),
            description: row.get(8)?,
            assignee_id: row.get(9)?,
            due_date: row.get(10)?,
            tags: row.get(11)?,
            created_at: row.get::<_, String>(12)?.parse().unwrap_or_else(|_| Utc::now()),
            updated_at: row.get::<_, String>(13)?.parse().unwrap_or_else(|_| Utc::now()),
        })
    }

    const TASK_COLUMNS: &'static str = "id, project_id, parent_id, sprint_id, title, task_type, status, priority, description, assignee_id, due_date, tags, created_at, updated_at";

    pub fn get_all_tasks(&self) -> SqliteResult<Vec<Task>> {
        let mut stmt = self.conn.prepare(
            &format!("SELECT {} FROM tasks ORDER BY created_at DESC", Self::TASK_COLUMNS)
        )?;
        let tasks = stmt.query_map([], |row| self.map_task_row(row))?.filter_map(|r| r.ok()).collect();
        Ok(tasks)
    }

    pub fn get_tasks_by_project(&self, project_id: &str) -> SqliteResult<Vec<Task>> {
        let mut stmt = self.conn.prepare(
            &format!("SELECT {} FROM tasks WHERE project_id = ? ORDER BY created_at DESC", Self::TASK_COLUMNS)
        )?;
        let tasks = stmt.query_map(params![project_id], |row| self.map_task_row(row))?.filter_map(|r| r.ok()).collect();
        Ok(tasks)
    }

    pub fn get_tasks_by_status(&self, project_id: &str, status: &str) -> SqliteResult<Vec<Task>> {
        let mut stmt = self.conn.prepare(
            &format!("SELECT {} FROM tasks WHERE project_id = ? AND status = ? ORDER BY created_at DESC", Self::TASK_COLUMNS)
        )?;
        let tasks = stmt.query_map(params![project_id, status], |row| self.map_task_row(row))?.filter_map(|r| r.ok()).collect();
        Ok(tasks)
    }

    pub fn get_task(&self, id: &str) -> SqliteResult<Option<Task>> {
        let mut stmt = self.conn.prepare(
            &format!("SELECT {} FROM tasks WHERE id = ?", Self::TASK_COLUMNS)
        )?;
        let mut rows = stmt.query(params![id])?;
        if let Some(row) = rows.next()? {
            Ok(Some(self.map_task_row(row)?))
        } else {
            Ok(None)
        }
    }

    pub fn get_sub_tasks(&self, parent_id: &str) -> SqliteResult<Vec<Task>> {
        let mut stmt = self.conn.prepare(
            &format!("SELECT {} FROM tasks WHERE parent_id = ? ORDER BY created_at DESC", Self::TASK_COLUMNS)
        )?;
        let tasks = stmt.query_map(params![parent_id], |row| self.map_task_row(row))?.filter_map(|r| r.ok()).collect();
        Ok(tasks)
    }

    pub fn create_task(&self, req: &CreateTaskRequest) -> SqliteResult<Task> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now();
        self.conn.execute(
            "INSERT INTO tasks (id, project_id, parent_id, sprint_id, title, task_type, status, priority, description, assignee_id, due_date, tags, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                id, req.project_id, req.parent_id, req.sprint_id, req.title,
                req.task_type.to_string(), req.status.to_string(), req.priority.to_string(),
                req.description, req.assignee_id, req.due_date, req.tags,
                now.to_rfc3339(), now.to_rfc3339()
            ]
        )?;
        Ok(Task {
            id,
            project_id: req.project_id.clone(),
            parent_id: req.parent_id.clone(),
            sprint_id: req.sprint_id.clone(),
            title: req.title.clone(),
            task_type: req.task_type.clone(),
            status: req.status.clone(),
            priority: req.priority.clone(),
            description: req.description.clone(),
            assignee_id: req.assignee_id.clone(),
            due_date: req.due_date.clone(),
            tags: req.tags.clone(),
            created_at: now,
            updated_at: now,
        })
    }

    pub fn update_task(&self, req: &UpdateTaskRequest) -> SqliteResult<Task> {
        let now = Utc::now();
        // If task_type is not provided, keep the existing one
        let task_type_str = req.task_type.clone().map(|t| t.to_string());
        if let Some(tt) = task_type_str {
            self.conn.execute(
                "UPDATE tasks SET title = ?, description = ?, task_type = ?, parent_id = ?, status = ?, priority = ?, assignee_id = ?, sprint_id = ?, due_date = ?, tags = ?, updated_at = ? WHERE id = ?",
                params![req.title, req.description, tt, req.parent_id, req.status.to_string(), req.priority.to_string(), req.assignee_id, req.sprint_id, req.due_date, req.tags, now.to_rfc3339(), req.id]
            )?;
        } else {
            self.conn.execute(
                "UPDATE tasks SET title = ?, description = ?, parent_id = ?, status = ?, priority = ?, assignee_id = ?, sprint_id = ?, due_date = ?, tags = ?, updated_at = ? WHERE id = ?",
                params![req.title, req.description, req.parent_id, req.status.to_string(), req.priority.to_string(), req.assignee_id, req.sprint_id, req.due_date, req.tags, now.to_rfc3339(), req.id]
            )?;
        }
        self.get_task(&req.id)?.ok_or_else(|| rusqlite::Error::QueryReturnedNoRows)
    }

    pub fn move_task(&self, task_id: &str, new_status: &TaskStatus) -> SqliteResult<Task> {
        let now = Utc::now();
        self.conn.execute(
            "UPDATE tasks SET status = ?, updated_at = ? WHERE id = ?",
            params![new_status.to_string(), now.to_rfc3339(), task_id]
        )?;
        self.get_task(task_id)?.ok_or_else(|| rusqlite::Error::QueryReturnedNoRows)
    }

    pub fn delete_task(&self, id: &str) -> SqliteResult<()> {
        self.conn.execute("DELETE FROM tasks WHERE id = ?", params![id])?;
        Ok(())
    }

    pub fn search_tasks(&self, req: &SearchTasksRequest) -> SqliteResult<Vec<Task>> {
        let mut sql = format!("SELECT {} FROM tasks WHERE project_id = ?", Self::TASK_COLUMNS);
        let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(req.project_id.clone())];

        if let Some(ref keyword) = req.keyword {
            sql.push_str(" AND (title LIKE ? OR description LIKE ?)");
            let pattern = format!("%{}%", keyword);
            param_values.push(Box::new(pattern.clone()));
            param_values.push(Box::new(pattern));
        }
        if let Some(ref status) = req.status {
            sql.push_str(" AND status = ?");
            param_values.push(Box::new(status.clone()));
        }
        if let Some(ref priority) = req.priority {
            sql.push_str(" AND priority = ?");
            param_values.push(Box::new(priority.clone()));
        }
        if let Some(ref assignee_id) = req.assignee_id {
            sql.push_str(" AND assignee_id = ?");
            param_values.push(Box::new(assignee_id.clone()));
        }
        if let Some(ref task_type) = req.task_type {
            sql.push_str(" AND task_type = ?");
            param_values.push(Box::new(task_type.clone()));
        }
        if let Some(ref sprint_id) = req.sprint_id {
            sql.push_str(" AND sprint_id = ?");
            param_values.push(Box::new(sprint_id.clone()));
        }

        sql.push_str(" ORDER BY created_at DESC");

        let params: Vec<&dyn rusqlite::types::ToSql> = param_values.iter().map(|p| p.as_ref()).collect();
        let mut stmt = self.conn.prepare(&sql)?;
        let tasks = stmt.query_map(params.as_slice(), |row| self.map_task_row(row))?.filter_map(|r| r.ok()).collect();
        Ok(tasks)
    }

    // ==================== Comment operations ====================

    pub fn get_comments_by_task(&self, task_id: &str) -> SqliteResult<Vec<Comment>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, task_id, author_id, content, created_at FROM comments WHERE task_id = ? ORDER BY created_at ASC"
        )?;
        let comments = stmt.query_map(params![task_id], |row| {
            Ok(Comment {
                id: row.get(0)?,
                task_id: row.get(1)?,
                author_id: row.get(2)?,
                content: row.get(3)?,
                created_at: row.get::<_, String>(4)?.parse().unwrap_or_else(|_| Utc::now()),
            })
        })?.filter_map(|r| r.ok()).collect();
        Ok(comments)
    }

    pub fn create_comment(&self, req: &CreateCommentRequest) -> SqliteResult<Comment> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now();
        self.conn.execute(
            "INSERT INTO comments (id, task_id, author_id, content, created_at) VALUES (?, ?, ?, ?, ?)",
            params![id, req.task_id, req.author_id, req.content, now.to_rfc3339()]
        )?;
        Ok(Comment {
            id,
            task_id: req.task_id.clone(),
            author_id: req.author_id.clone(),
            content: req.content.clone(),
            created_at: now,
        })
    }

    pub fn delete_comment(&self, id: &str) -> SqliteResult<()> {
        self.conn.execute("DELETE FROM comments WHERE id = ?", params![id])?;
        Ok(())
    }

    // ==================== Sprint operations ====================

    pub fn get_all_sprints(&self) -> SqliteResult<Vec<Sprint>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, name, goal, status, start_date, end_date, created_at FROM sprints ORDER BY created_at DESC"
        )?;
        let sprints = stmt.query_map([], |row| {
            let status_str: String = row.get(4)?;
            Ok(Sprint {
                id: row.get(0)?,
                project_id: row.get(1)?,
                name: row.get(2)?,
                goal: row.get(3)?,
                status: status_str.parse().unwrap_or(SprintStatus::Planning),
                start_date: row.get(5)?,
                end_date: row.get(6)?,
                created_at: row.get::<_, String>(7)?.parse().unwrap_or_else(|_| Utc::now()),
            })
        })?.filter_map(|r| r.ok()).collect();
        Ok(sprints)
    }

    pub fn get_sprints_by_project(&self, project_id: &str) -> SqliteResult<Vec<Sprint>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, name, goal, status, start_date, end_date, created_at FROM sprints WHERE project_id = ? ORDER BY created_at DESC"
        )?;
        let sprints = stmt.query_map(params![project_id], |row| {
            let status_str: String = row.get(4)?;
            Ok(Sprint {
                id: row.get(0)?,
                project_id: row.get(1)?,
                name: row.get(2)?,
                goal: row.get(3)?,
                status: status_str.parse().unwrap_or(SprintStatus::Planning),
                start_date: row.get(5)?,
                end_date: row.get(6)?,
                created_at: row.get::<_, String>(7)?.parse().unwrap_or_else(|_| Utc::now()),
            })
        })?.filter_map(|r| r.ok()).collect();
        Ok(sprints)
    }

    pub fn get_sprint(&self, id: &str) -> SqliteResult<Option<Sprint>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, name, goal, status, start_date, end_date, created_at FROM sprints WHERE id = ?"
        )?;
        let mut rows = stmt.query(params![id])?;
        if let Some(row) = rows.next()? {
            let status_str: String = row.get(4)?;
            Ok(Some(Sprint {
                id: row.get(0)?,
                project_id: row.get(1)?,
                name: row.get(2)?,
                goal: row.get(3)?,
                status: status_str.parse().unwrap_or(SprintStatus::Planning),
                start_date: row.get(5)?,
                end_date: row.get(6)?,
                created_at: row.get::<_, String>(7)?.parse().unwrap_or_else(|_| Utc::now()),
            }))
        } else {
            Ok(None)
        }
    }

    pub fn create_sprint(&self, req: &CreateSprintRequest) -> SqliteResult<Sprint> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now();
        self.conn.execute(
            "INSERT INTO sprints (id, project_id, name, goal, status, start_date, end_date, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            params![id, req.project_id, req.name, req.goal, SprintStatus::Planning.to_string(), req.start_date, req.end_date, now.to_rfc3339()]
        )?;
        Ok(Sprint {
            id,
            project_id: req.project_id.clone(),
            name: req.name.clone(),
            goal: req.goal.clone(),
            status: SprintStatus::Planning,
            start_date: req.start_date.clone(),
            end_date: req.end_date.clone(),
            created_at: now,
        })
    }

    pub fn update_sprint(&self, req: &UpdateSprintRequest) -> SqliteResult<Sprint> {
        self.conn.execute(
            "UPDATE sprints SET name = ?, goal = ?, status = ?, start_date = ?, end_date = ? WHERE id = ?",
            params![req.name, req.goal, req.status.to_string(), req.start_date, req.end_date, req.id]
        )?;
        self.get_sprint(&req.id)?.ok_or_else(|| rusqlite::Error::QueryReturnedNoRows)
    }

    pub fn delete_sprint(&self, id: &str) -> SqliteResult<()> {
        self.conn.execute("DELETE FROM sprints WHERE id = ?", params![id])?;
        Ok(())
    }

    pub fn get_sprint_stats(&self, sprint_id: &str) -> SqliteResult<SprintStats> {
        let mut stmt = self.conn.prepare(
            "SELECT status, COUNT(*) as count FROM tasks WHERE sprint_id = ? GROUP BY status"
        )?;
        let mut total = 0;
        let mut completed = 0;
        let mut todo = 0;
        let mut in_progress = 0;
        let mut review = 0;
        let rows = stmt.query_map(params![sprint_id], |row| {
            let status: String = row.get(0)?;
            let count: i32 = row.get(1)?;
            Ok((status, count))
        })?;
        for r in rows.flatten() {
            total += r.1;
            match r.0.parse::<TaskStatus>() {
                Ok(TaskStatus::Done) => completed += r.1,
                Ok(TaskStatus::Todo) => todo += r.1,
                Ok(TaskStatus::InProgress) => in_progress += r.1,
                Ok(TaskStatus::Review) => review += r.1,
                _ => {}
            }
        }
        Ok(SprintStats {
            sprint_id: sprint_id.to_string(),
            total_tasks: total,
            completed_tasks: completed,
            todo_tasks: todo,
            in_progress_tasks: in_progress,
            review_tasks: review,
            total_story_points: total * 2,
            completed_story_points: completed * 2,
        })
    }

    // ==================== Export/Import ====================

    pub fn export_data(&self) -> SqliteResult<ExportData> {
        let projects = self.get_all_projects()?;
        let members = self.get_all_members()?;
        let tasks = self.get_all_tasks()?;
        let sprints = self.get_all_sprints()?;
        // Export all comments
        let mut stmt = self.conn.prepare(
            "SELECT id, task_id, author_id, content, created_at FROM comments ORDER BY created_at ASC"
        )?;
        let comments = stmt.query_map([], |row| {
            Ok(Comment {
                id: row.get(0)?,
                task_id: row.get(1)?,
                author_id: row.get(2)?,
                content: row.get(3)?,
                created_at: row.get::<_, String>(4)?.parse().unwrap_or_else(|_| Utc::now()),
            })
        })?.filter_map(|r| r.ok()).collect();

        Ok(ExportData {
            version: "1.0".to_string(),
            exported_at: Utc::now(),
            projects,
            members,
            tasks,
            sprints,
            comments,
        })
    }

    pub fn import_data(&self, data: &ExportData) -> SqliteResult<()> {
        for project in &data.projects {
            self.conn.execute(
                "INSERT OR REPLACE INTO projects (id, name, description, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
                params![project.id, project.name, project.description, project.status.to_string(), project.created_at.to_rfc3339(), project.updated_at.to_rfc3339()]
            )?;
        }
        for member in &data.members {
            self.conn.execute(
                "INSERT OR REPLACE INTO members (id, project_id, name, email, role, avatar_color, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
                params![member.id, member.project_id, member.name, member.email, member.role.to_string(), member.avatar_color, member.created_at.to_rfc3339()]
            )?;
        }
        for sprint in &data.sprints {
            self.conn.execute(
                "INSERT OR REPLACE INTO sprints (id, project_id, name, goal, status, start_date, end_date, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                params![sprint.id, sprint.project_id, sprint.name, sprint.goal, sprint.status.to_string(), sprint.start_date, sprint.end_date, sprint.created_at.to_rfc3339()]
            )?;
        }
        for task in &data.tasks {
            self.conn.execute(
                "INSERT OR REPLACE INTO tasks (id, project_id, parent_id, sprint_id, title, task_type, status, priority, description, assignee_id, due_date, tags, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                params![task.id, task.project_id, task.parent_id, task.sprint_id, task.title, task.task_type.to_string(), task.status.to_string(), task.priority.to_string(), task.description, task.assignee_id, task.due_date, task.tags, task.created_at.to_rfc3339(), task.updated_at.to_rfc3339()]
            )?;
        }
        for comment in &data.comments {
            self.conn.execute(
                "INSERT OR REPLACE INTO comments (id, task_id, author_id, content, created_at) VALUES (?, ?, ?, ?, ?)",
                params![comment.id, comment.task_id, comment.author_id, comment.content, comment.created_at.to_rfc3339()]
            )?;
        }
        Ok(())
    }

    // ==================== CSV Export ====================

    pub fn export_tasks_csv(&self, project_id: &str) -> SqliteResult<String> {
        let tasks = self.get_tasks_by_project(project_id)?;
        let mut csv = String::from("ID,标题,类型,状态,优先级,负责人,截止日期,Sprint,标签,创建时间,更新时间\n");
        for task in tasks {
            csv.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{},{}\n",
                task.id,
                csv_escape(&task.title),
                task.task_type,
                task.status,
                task.priority,
                task.assignee_id.as_deref().unwrap_or(""),
                task.due_date.as_deref().unwrap_or(""),
                task.sprint_id.as_deref().unwrap_or(""),
                task.tags.as_deref().unwrap_or(""),
                task.created_at.to_rfc3339(),
                task.updated_at.to_rfc3339()
            ));
        }
        Ok(csv)
    }

    // ==================== Weekly Report ====================

    pub fn generate_weekly_report(&self, project_id: &str, assignee_id: Option<&str>) -> SqliteResult<String> {
        let tasks = self.get_tasks_by_project(project_id)?;
        let now = Utc::now();
        let week_ago = now - chrono::Duration::days(7);

        let completed_this_week: Vec<&Task> = tasks.iter()
            .filter(|t| {
                t.status == TaskStatus::Done
                && t.updated_at >= week_ago
                && assignee_id.map_or(true, |aid| t.assignee_id.as_deref() == Some(aid))
            })
            .collect();

        let in_progress: Vec<&Task> = tasks.iter()
            .filter(|t| {
                t.status != TaskStatus::Done
                && assignee_id.map_or(true, |aid| t.assignee_id.as_deref() == Some(aid))
            })
            .collect();

        let mut report = String::new();
        report.push_str("# 周报\n\n");
        report.push_str(&format!("**生成时间**: {}\n\n", now.format("%Y-%m-%d %H:%M")));
        report.push_str(&format!("**统计周期**: {} 至 {}\n\n", week_ago.format("%Y-%m-%d"), now.format("%Y-%m-%d")));

        report.push_str("## 本周完成任务\n\n");
        if completed_this_week.is_empty() {
            report.push_str("暂无完成任务。\n\n");
        } else {
            for task in &completed_this_week {
                report.push_str(&format!("- [{}] {} ({})\n", task.task_type, task.title, task.priority));
            }
            report.push_str(&format!("\n共完成 {} 项任务。\n\n", completed_this_week.len()));
        }

        report.push_str("## 进行中/待办任务\n\n");
        if in_progress.is_empty() {
            report.push_str("暂无进行中任务。\n\n");
        } else {
            for task in &in_progress {
                let status_cn = match task.status {
                    TaskStatus::Todo => "待办",
                    TaskStatus::InProgress => "进行中",
                    TaskStatus::Review => "审核中",
                    TaskStatus::Done => "已完成",
                };
                report.push_str(&format!("- [{}] {} — {} ({})\n", task.task_type, task.title, status_cn, task.priority));
            }
            report.push_str(&format!("\n共 {} 项未完成任务。\n", in_progress.len()));
        }

        Ok(report)
    }
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn rand_index(len: usize) -> usize {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    rng.gen_range(0..len)
}
