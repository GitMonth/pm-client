import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'

export type TaskStatus = 'todo' | 'in_progress' | 'review' | 'done'
export type TaskPriority = 'low' | 'medium' | 'high' | 'critical'
export type TaskType = 'epic' | 'story' | 'task'

export interface Task {
  id: string
  project_id: string
  parent_id?: string
  sprint_id?: string
  title: string
  description?: string
  task_type: TaskType
  status: TaskStatus
  priority: TaskPriority
  assignee_id?: string
  due_date?: string
  tags?: string
  created_at: string
  updated_at: string
}

export interface Comment {
  id: string
  task_id: string
  author_id?: string
  content: string
  created_at: string
}

export const useTaskStore = defineStore('task', () => {
  const tasks = ref<Task[]>([])
  const comments = ref<Comment[]>([])
  const loading = ref(false)
  const error = ref<string | null>(null)

  const tasksByStatus = computed(() => {
    const grouped: Record<TaskStatus, Task[]> = {
      todo: [],
      in_progress: [],
      review: [],
      done: []
    }
    tasks.value.forEach(task => {
      if (grouped[task.status]) {
        grouped[task.status].push(task)
      }
    })
    return grouped
  })

  const topLevelTasks = computed(() =>
    tasks.value.filter(t => !t.parent_id)
  )

  async function fetchTasks(projectId: string) {
    loading.value = true
    error.value = null
    try {
      tasks.value = await invoke<Task[]>('get_tasks_by_project', { projectId })
    } catch (e) {
      error.value = String(e)
      console.error('获取任务失败:', e)
    } finally {
      loading.value = false
    }
  }

  async function getSubTasks(parentId: string): Promise<Task[]> {
    try {
      return await invoke<Task[]>('get_sub_tasks', { parentId })
    } catch (e) {
      console.error('获取子任务失败:', e)
      return []
    }
  }

  async function createTask(req: {
    project_id: string
    parent_id?: string
    sprint_id?: string
    title: string
    description?: string
    task_type: TaskType
    status: TaskStatus
    priority: TaskPriority
    assignee_id?: string
    due_date?: string
    tags?: string
  }) {
    try {
      const task = await invoke<Task>('create_task', { req })
      tasks.value.unshift(task)
      return task
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  async function updateTask(req: {
    id: string
    title: string
    description?: string
    task_type?: TaskType
    parent_id?: string
    status: TaskStatus
    priority: TaskPriority
    assignee_id?: string
    sprint_id?: string
    due_date?: string
    tags?: string
  }) {
    try {
      const task = await invoke<Task>('update_task', { req })
      const index = tasks.value.findIndex(t => t.id === req.id)
      if (index !== -1) {
        tasks.value[index] = task
      }
      return task
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  async function moveTask(taskId: string, newStatus: TaskStatus) {
    try {
      const task = await invoke<Task>('move_task', {
        req: { task_id: taskId, new_status: newStatus }
      })
      const index = tasks.value.findIndex(t => t.id === taskId)
      if (index !== -1) {
        tasks.value[index] = task
      }
      return task
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  async function deleteTask(id: string) {
    try {
      await invoke('delete_task', { id })
      tasks.value = tasks.value.filter(t => t.id !== id)
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  async function searchTasks(req: {
    project_id: string
    keyword?: string
    status?: string
    priority?: string
    assignee_id?: string
    task_type?: string
    sprint_id?: string
  }) {
    try {
      return await invoke<Task[]>('search_tasks', { req })
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  // Comments
  async function fetchComments(taskId: string) {
    try {
      comments.value = await invoke<Comment[]>('get_comments_by_task', { taskId })
    } catch (e) {
      console.error('获取评论失败:', e)
    }
  }

  async function createComment(req: { task_id: string; author_id?: string; content: string }) {
    try {
      const comment = await invoke<Comment>('create_comment', { req })
      comments.value.push(comment)
      return comment
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  async function deleteComment(id: string) {
    try {
      await invoke('delete_comment', { id })
      comments.value = comments.value.filter(c => c.id !== id)
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  function getTasksByAssignee(assigneeId: string) {
    return tasks.value.filter(t => t.assignee_id === assigneeId)
  }

  function getSubTasksFor(parentId: string) {
    return tasks.value.filter(t => t.parent_id === parentId)
  }

  return {
    tasks,
    comments,
    tasksByStatus,
    topLevelTasks,
    loading,
    error,
    fetchTasks,
    getSubTasks,
    createTask,
    updateTask,
    moveTask,
    deleteTask,
    searchTasks,
    fetchComments,
    createComment,
    deleteComment,
    getTasksByAssignee,
    getSubTasksFor
  }
})
