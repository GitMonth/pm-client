import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'

export type MemberRole = 'admin' | 'member'

export interface Member {
  id: string
  project_id: string
  name: string
  email?: string
  role: MemberRole
  avatar_color: string
  created_at: string
}

export const useMemberStore = defineStore('member', () => {
  const members = ref<Member[]>([])
  const loading = ref(false)
  const error = ref<string | null>(null)

  const projectMembers = computed(() => (projectId: string) =>
    members.value.filter(m => m.project_id === projectId)
  )

  async function fetchMembers() {
    loading.value = true
    error.value = null
    try {
      members.value = await invoke<Member[]>('get_all_members')
    } catch (e) {
      error.value = String(e)
      console.error('获取成员失败:', e)
    } finally {
      loading.value = false
    }
  }

  async function fetchMembersByProject(projectId: string) {
    loading.value = true
    error.value = null
    try {
      const result = await invoke<Member[]>('get_members_by_project', { projectId })
      // Merge into members, replacing existing entries for this project
      const others = members.value.filter(m => m.project_id !== projectId)
      members.value = [...others, ...result]
    } catch (e) {
      error.value = String(e)
      console.error('获取项目成员失败:', e)
    } finally {
      loading.value = false
    }
  }

  async function createMember(projectId: string, name: string, email?: string, role: MemberRole = 'member') {
    try {
      const member = await invoke<Member>('create_member', {
        req: { project_id: projectId, name, email, role }
      })
      members.value.push(member)
      return member
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  async function updateMember(id: string, name: string, role: MemberRole, email?: string) {
    try {
      const member = await invoke<Member>('update_member', {
        req: { id, name, email, role }
      })
      const index = members.value.findIndex(m => m.id === id)
      if (index !== -1) {
        members.value[index] = member
      }
      return member
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  async function deleteMember(id: string) {
    try {
      await invoke('delete_member', { id })
      members.value = members.value.filter(m => m.id !== id)
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  function getMemberById(id: string) {
    return members.value.find(m => m.id === id)
  }

  function getMembersForProject(projectId: string) {
    return members.value.filter(m => m.project_id === projectId)
  }

  function getInitials(name: string) {
    return name
      .split(' ')
      .map(n => n[0])
      .join('')
      .toUpperCase()
      .slice(0, 2)
  }

  return {
    members,
    loading,
    error,
    projectMembers,
    fetchMembers,
    fetchMembersByProject,
    createMember,
    updateMember,
    deleteMember,
    getMemberById,
    getMembersForProject,
    getInitials
  }
})
