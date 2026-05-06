import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'

export type ProjectStatus = 'active' | 'archived'

export interface Project {
  id: string
  name: string
  description?: string
  status: ProjectStatus
  created_at: string
  updated_at: string
}

export const useProjectStore = defineStore('project', () => {
  const projects = ref<Project[]>([])
  const currentProjectId = ref<string | null>(null)
  const loading = ref(false)
  const error = ref<string | null>(null)

  const currentProject = computed(() =>
    projects.value.find(p => p.id === currentProjectId.value)
  )

  const activeProjects = computed(() =>
    projects.value.filter(p => p.status === 'active')
  )

  const archivedProjects = computed(() =>
    projects.value.filter(p => p.status === 'archived')
  )

  async function fetchProjects() {
    loading.value = true
    error.value = null
    try {
      projects.value = await invoke<Project[]>('get_all_projects')
    } catch (e) {
      error.value = String(e)
      console.error('获取项目失败:', e)
    } finally {
      loading.value = false
    }
  }

  async function createProject(name: string, description?: string) {
    try {
      const project = await invoke<Project>('create_project', {
        req: { name, description }
      })
      projects.value.unshift(project)
      currentProjectId.value = project.id
      return project
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  async function updateProject(id: string, name: string, description?: string, status?: ProjectStatus) {
    try {
      const project = await invoke<Project>('update_project', {
        req: { id, name, description, status }
      })
      const index = projects.value.findIndex(p => p.id === id)
      if (index !== -1) {
        projects.value[index] = project
      }
      return project
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  async function archiveProject(id: string) {
    const project = projects.value.find(p => p.id === id)
    if (!project) return
    return updateProject(id, project.name, project.description || undefined, 'archived')
  }

  async function deleteProject(id: string) {
    try {
      await invoke('delete_project', { id })
      projects.value = projects.value.filter(p => p.id !== id)
      if (currentProjectId.value === id) {
        currentProjectId.value = projects.value[0]?.id || null
      }
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  function selectProject(id: string) {
    currentProjectId.value = id
  }

  return {
    projects,
    currentProjectId,
    currentProject,
    activeProjects,
    archivedProjects,
    loading,
    error,
    fetchProjects,
    createProject,
    updateProject,
    archiveProject,
    deleteProject,
    selectProject
  }
})
