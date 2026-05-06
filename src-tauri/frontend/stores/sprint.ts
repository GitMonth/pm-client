import { defineStore } from 'pinia'
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'

export type SprintStatus = 'planning' | 'active' | 'completed'

export interface Sprint {
  id: string
  project_id: string
  name: string
  goal?: string
  status: SprintStatus
  start_date?: string
  end_date?: string
  created_at: string
}

export interface SprintStats {
  sprint_id: string
  total_tasks: number
  completed_tasks: number
  todo_tasks: number
  in_progress_tasks: number
  review_tasks: number
  total_story_points: number
  completed_story_points: number
}

export const useSprintStore = defineStore('sprint', () => {
  const sprints = ref<Sprint[]>([])
  const currentSprintId = ref<string | null>(null)
  const stats = ref<SprintStats | null>(null)
  const loading = ref(false)
  const error = ref<string | null>(null)

  async function fetchSprints() {
    loading.value = true
    error.value = null
    try {
      sprints.value = await invoke<Sprint[]>('get_all_sprints')
      const activeSprint = sprints.value.find(s => s.status === 'active')
      if (activeSprint) {
        currentSprintId.value = activeSprint.id
        await fetchStats(activeSprint.id)
      }
    } catch (e) {
      error.value = String(e)
      console.error('获取Sprint失败:', e)
    } finally {
      loading.value = false
    }
  }

  async function fetchSprintsByProject(projectId: string) {
    loading.value = true
    error.value = null
    try {
      sprints.value = await invoke<Sprint[]>('get_sprints_by_project', { projectId })
      const activeSprint = sprints.value.find(s => s.status === 'active')
      if (activeSprint) {
        currentSprintId.value = activeSprint.id
        await fetchStats(activeSprint.id)
      }
    } catch (e) {
      error.value = String(e)
      console.error('获取项目Sprint失败:', e)
    } finally {
      loading.value = false
    }
  }

  async function createSprint(req: {
    project_id: string
    name: string
    goal?: string
    start_date?: string
    end_date?: string
  }) {
    try {
      const sprint = await invoke<Sprint>('create_sprint', { req })
      sprints.value.unshift(sprint)
      return sprint
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  async function updateSprint(req: {
    id: string
    name: string
    goal?: string
    status: SprintStatus
    start_date?: string
    end_date?: string
  }) {
    try {
      const sprint = await invoke<Sprint>('update_sprint', { req })
      const index = sprints.value.findIndex(s => s.id === req.id)
      if (index !== -1) {
        sprints.value[index] = sprint
      }
      return sprint
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  async function deleteSprint(id: string) {
    try {
      await invoke('delete_sprint', { id })
      sprints.value = sprints.value.filter(s => s.id !== id)
      if (currentSprintId.value === id) {
        currentSprintId.value = null
        stats.value = null
      }
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  async function fetchStats(sprintId: string) {
    try {
      stats.value = await invoke<SprintStats>('get_sprint_stats', { sprintId })
    } catch (e) {
      error.value = String(e)
      console.error('获取Sprint统计失败:', e)
    }
  }

  function getStatusLabel(status: SprintStatus) {
    const labels: Record<SprintStatus, string> = {
      planning: '规划中',
      active: '进行中',
      completed: '已完成'
    }
    return labels[status]
  }

  function getStatusColor(status: SprintStatus) {
    const colors: Record<SprintStatus, string> = {
      planning: 'bg-gray-100 text-gray-700',
      active: 'bg-green-100 text-green-700',
      completed: 'bg-blue-100 text-blue-700'
    }
    return colors[status]
  }

  return {
    sprints,
    currentSprintId,
    stats,
    loading,
    error,
    fetchSprints,
    fetchSprintsByProject,
    createSprint,
    updateSprint,
    deleteSprint,
    fetchStats,
    getStatusLabel,
    getStatusColor
  }
})
