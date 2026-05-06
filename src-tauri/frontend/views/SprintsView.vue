<script setup lang="ts">
import { ref, computed } from 'vue'
import { useRoute } from 'vue-router'
import { useSprintStore, type Sprint, type SprintStatus } from '../stores/sprint'
import { useProjectStore } from '../stores/project'

const route = useRoute()
const sprintStore = useSprintStore()
const projectStore = useProjectStore()

const projectId = computed(() => route.params.id as string)

const showSprintModal = ref(false)
const editingSprint = ref<Sprint | null>(null)
const formData = ref({ name: '', goal: '', status: 'planning' as SprintStatus, start_date: '', end_date: '' })

const activeSprints = computed(() => sprintStore.sprints.filter(s => s.status === 'active'))
const planningSprints = computed(() => sprintStore.sprints.filter(s => s.status === 'planning'))
const completedSprints = computed(() => sprintStore.sprints.filter(s => s.status === 'completed'))

function openNewSprintModal() {
  editingSprint.value = null
  formData.value = { name: '', goal: '', status: 'planning', start_date: '', end_date: '' }
  showSprintModal.value = true
}

function openEditModal(sprint: Sprint) {
  editingSprint.value = sprint
  formData.value = {
    name: sprint.name, goal: sprint.goal || '', status: sprint.status,
    start_date: sprint.start_date || '', end_date: sprint.end_date || ''
  }
  showSprintModal.value = true
}

async function saveSprint() {
  if (!formData.value.name.trim()) return
  try {
    if (editingSprint.value) {
      await sprintStore.updateSprint({
        id: editingSprint.value.id, name: formData.value.name, goal: formData.value.goal || undefined,
        status: formData.value.status, start_date: formData.value.start_date || undefined, end_date: formData.value.end_date || undefined
      })
    } else {
      await sprintStore.createSprint({
        project_id: projectId.value, name: formData.value.name, goal: formData.value.goal || undefined,
        start_date: formData.value.start_date || undefined, end_date: formData.value.end_date || undefined
      })
    }
    showSprintModal.value = false
  } catch (e) { console.error('保存Sprint失败:', e) }
}

async function deleteSprint(sprint: Sprint) {
  if (confirm(`确定要删除Sprint "${sprint.name}" 吗？`)) {
    await sprintStore.deleteSprint(sprint.id)
  }
}

function formatDate(dateStr?: string) {
  if (!dateStr) return '-'
  return new Date(dateStr).toLocaleDateString('zh-CN', { month: 'short', day: 'numeric' })
}

function getDaysRemaining(endDate?: string) {
  if (!endDate) return null
  return Math.ceil((new Date(endDate).getTime() - Date.now()) / (1000 * 60 * 60 * 24))
}
</script>

<template>
  <div class="h-full overflow-auto p-6">
    <header class="mb-6">
      <div class="flex items-center justify-between">
        <div>
          <h1 class="text-xl font-bold text-[#333]">Sprint 管理</h1>
          <p class="text-gray-500 text-sm mt-1">管理项目的迭代周期</p>
        </div>
        <button @click="openNewSprintModal" class="btn-primary flex items-center gap-2">
          <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" /></svg>
          新建 Sprint
        </button>
      </div>
    </header>

    <!-- Sprint Status Tabs -->
    <div class="flex gap-6 mb-6 border-b border-gray-200">
      <div class="pb-2 border-b-2 border-primary-500 text-sm font-medium text-primary-600">全部 ({{ sprintStore.sprints.length }})</div>
      <div class="pb-2 text-sm text-gray-500">进行中 ({{ activeSprints.length }})</div>
      <div class="pb-2 text-sm text-gray-500">规划中 ({{ planningSprints.length }})</div>
      <div class="pb-2 text-sm text-gray-500">已完成 ({{ completedSprints.length }})</div>
    </div>

    <div class="space-y-4">
      <div v-for="sprint in sprintStore.sprints" :key="sprint.id" class="card p-5 hover:shadow-md transition-shadow duration-200">
        <div class="flex items-start justify-between mb-3">
          <div>
            <div class="flex items-center gap-2">
              <h3 class="font-semibold text-[#333]">{{ sprint.name }}</h3>
              <span class="badge" :class="sprintStore.getStatusColor(sprint.status)">{{ sprintStore.getStatusLabel(sprint.status) }}</span>
            </div>
            <p v-if="sprint.goal" class="text-sm text-gray-500 mt-1">{{ sprint.goal }}</p>
          </div>
          <div class="flex items-center gap-1 flex-shrink-0">
            <button @click="openEditModal(sprint)" class="p-2 hover:bg-gray-100 rounded-lg transition-colors" title="编辑">
              <svg class="w-4 h-4 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" /></svg>
            </button>
            <button @click="deleteSprint(sprint)" class="p-2 hover:bg-red-50 rounded-lg transition-colors" title="删除">
              <svg class="w-4 h-4 text-red-400" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" /></svg>
            </button>
          </div>
        </div>
        <div class="flex items-center gap-6 text-sm text-gray-500">
          <span class="flex items-center gap-1">
            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 7V3m8 4V3m-9 8h10M5 21h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z" /></svg>
            {{ formatDate(sprint.start_date) }} — {{ formatDate(sprint.end_date) }}
          </span>
          <span v-if="sprint.status === 'active' && getDaysRemaining(sprint.end_date) !== null"
            class="flex items-center gap-1" :class="getDaysRemaining(sprint.end_date)! < 0 ? 'text-red-500' : 'text-primary-500'">
            {{ getDaysRemaining(sprint.end_date)! < 0 ? '已超期' : `剩余 ${getDaysRemaining(sprint.end_date)} 天` }}
          </span>
        </div>
      </div>
    </div>

    <div v-if="sprintStore.sprints.length === 0" class="text-center py-16">
      <div class="w-16 h-16 mx-auto bg-gray-100 rounded-full flex items-center justify-center">
        <svg class="w-8 h-8 text-gray-300" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 10V3L4 14h7v7l9-11h-7z" /></svg>
      </div>
      <p class="text-gray-500 mt-4">暂无 Sprint</p>
      <p class="text-sm text-gray-400 mt-1">创建一个Sprint来开始管理迭代</p>
    </div>

    <!-- Sprint Modal -->
    <Teleport to="body">
      <div v-if="showSprintModal" class="fixed inset-0 bg-black/40 flex items-center justify-center z-50 modal-backdrop" @click.self="showSprintModal = false">
        <div class="bg-white rounded-xl p-6 w-[520px] shadow-xl modal-content">
          <h2 class="text-lg font-bold text-[#333] mb-4">{{ editingSprint ? '编辑 Sprint' : '新建 Sprint' }}</h2>
          <div class="space-y-4">
            <div><label class="block text-sm font-medium text-gray-700 mb-1">名称</label><input v-model="formData.name" type="text" class="input-field" placeholder="例如：Sprint 1" @keyup.enter="saveSprint" /></div>
            <div><label class="block text-sm font-medium text-gray-700 mb-1">目标</label><textarea v-model="formData.goal" class="input-field resize-none" rows="2" placeholder="Sprint目标（可选）"></textarea></div>
            <div v-if="editingSprint"><label class="block text-sm font-medium text-gray-700 mb-1">状态</label><select v-model="formData.status" class="input-field"><option value="planning">规划中</option><option value="active">进行中</option><option value="completed">已完成</option></select></div>
            <div class="grid grid-cols-2 gap-4">
              <div><label class="block text-sm font-medium text-gray-700 mb-1">开始日期</label><input v-model="formData.start_date" type="date" class="input-field" /></div>
              <div><label class="block text-sm font-medium text-gray-700 mb-1">结束日期</label><input v-model="formData.end_date" type="date" class="input-field" /></div>
            </div>
          </div>
          <div class="flex justify-end gap-3 mt-6">
            <button @click="showSprintModal = false" class="btn-secondary">取消</button>
            <button @click="saveSprint" class="btn-primary">保存</button>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>
