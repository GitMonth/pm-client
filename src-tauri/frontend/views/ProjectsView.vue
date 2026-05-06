<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { useProjectStore, type Project } from '../stores/project'

const router = useRouter()
const projectStore = useProjectStore()

const showNewProjectModal = ref(false)
const showEditModal = ref(false)
const editingProject = ref<Project | null>(null)
const newProjectName = ref('')
const newProjectDesc = ref('')

onMounted(async () => {
  await projectStore.fetchProjects()
})

async function createProject() {
  if (!newProjectName.value.trim()) return
  try {
    const project = await projectStore.createProject(newProjectName.value, newProjectDesc.value || undefined)
    newProjectName.value = ''
    newProjectDesc.value = ''
    showNewProjectModal.value = false
    router.push(`/projects/${project.id}`)
  } catch (e) {
    console.error('创建项目失败:', e)
  }
}

function openEditModal(project: Project) {
  editingProject.value = project
  newProjectName.value = project.name
  newProjectDesc.value = project.description || ''
  showEditModal.value = true
}

async function saveEdit() {
  if (!editingProject.value || !newProjectName.value.trim()) return
  try {
    await projectStore.updateProject(
      editingProject.value.id,
      newProjectName.value,
      newProjectDesc.value || undefined
    )
    showEditModal.value = false
  } catch (e) {
    console.error('更新项目失败:', e)
  }
}

async function archiveProject(project: Project) {
  if (confirm(`确定要归档项目 "${project.name}" 吗？`)) {
    await projectStore.archiveProject(project.id)
  }
}

async function deleteProject(project: Project) {
  if (confirm(`确定要删除项目 "${project.name}" 吗？此操作不可恢复！`)) {
    await projectStore.deleteProject(project.id)
  }
}

function openProject(id: string) {
  router.push(`/projects/${id}`)
}

function formatDate(dateStr: string) {
  return new Date(dateStr).toLocaleDateString('zh-CN', {
    year: 'numeric',
    month: 'short',
    day: 'numeric'
  })
}
</script>

<template>
  <div class="h-full flex">
    <!-- Left: Brand -->
    <aside class="w-[220px] bg-white border-r border-gray-200 flex flex-col flex-shrink-0">
      <div class="p-5 border-b border-gray-100">
        <h1 class="text-lg font-bold text-primary-500">📋 PM Client</h1>
        <p class="text-xs text-gray-400 mt-1">轻量级 · 可离线 · 简洁高效</p>
      </div>
      <nav class="flex-1 p-3 space-y-1">
        <router-link
          to="/"
          class="sidebar-item active"
        >
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" />
          </svg>
          <span>项目列表</span>
        </router-link>
      </nav>
      <div class="p-3 border-t border-gray-100">
        <router-link to="/settings" class="sidebar-item">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
          </svg>
          <span>设置</span>
        </router-link>
      </div>
    </aside>

    <!-- Right: Content -->
    <main class="flex-1 bg-[#F5F5F5] overflow-auto p-6">
      <header class="mb-6">
        <div class="flex items-center justify-between">
          <div>
            <h1 class="text-xl font-bold text-[#333]">我的项目</h1>
            <p class="text-gray-500 text-sm mt-1">管理你的所有项目</p>
          </div>
          <button @click="showNewProjectModal = true" class="btn-primary flex items-center gap-2">
            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" />
            </svg>
            新建项目
          </button>
        </div>
      </header>

      <!-- Active Projects -->
      <h2 v-if="projectStore.activeProjects.length > 0" class="font-semibold text-[#333] mb-3 text-base">活跃项目</h2>
      <div class="grid grid-cols-3 gap-4 mb-8">
        <div
          v-for="project in projectStore.activeProjects"
          :key="project.id"
          class="card p-5 cursor-pointer hover:shadow-md transition-all duration-200 group"
          @click="openProject(project.id)"
        >
          <div class="flex items-start justify-between">
            <div class="flex-1 min-w-0">
              <h3 class="font-semibold text-[#333] truncate">{{ project.name }}</h3>
              <p class="text-sm text-gray-500 mt-1 line-clamp-2">{{ project.description || '暂无描述' }}</p>
              <p class="text-xs text-gray-400 mt-2">{{ formatDate(project.created_at) }}</p>
            </div>
            <div class="flex items-center gap-1 opacity-0 group-hover:opacity-100 transition-opacity flex-shrink-0 ml-2">
              <button @click.stop="openEditModal(project)" class="p-1.5 hover:bg-gray-100 rounded-lg" title="编辑">
                <svg class="w-4 h-4 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" />
                </svg>
              </button>
              <button @click.stop="archiveProject(project)" class="p-1.5 hover:bg-yellow-50 rounded-lg" title="归档">
                <svg class="w-4 h-4 text-yellow-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 8h14M5 8a2 2 0 110-4h14a2 2 0 110 4M5 8v10a2 2 0 002 2h10a2 2 0 002-2V8m-9 4h4" />
                </svg>
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- Archived Projects -->
      <h2 v-if="projectStore.archivedProjects.length > 0" class="font-semibold text-[#333] mb-3 text-base">已归档</h2>
      <div v-if="projectStore.archivedProjects.length > 0" class="grid grid-cols-3 gap-4">
        <div
          v-for="project in projectStore.archivedProjects"
          :key="project.id"
          class="card p-5 opacity-60 cursor-pointer hover:opacity-80 transition-all duration-200 group"
          @click="openProject(project.id)"
        >
          <div class="flex items-start justify-between">
            <div class="flex-1 min-w-0">
              <div class="flex items-center gap-2">
                <h3 class="font-semibold text-[#333] truncate">{{ project.name }}</h3>
                <span class="badge bg-gray-100 text-gray-500">已归档</span>
              </div>
              <p class="text-sm text-gray-500 mt-1 line-clamp-2">{{ project.description || '暂无描述' }}</p>
            </div>
            <div class="flex items-center gap-1 opacity-0 group-hover:opacity-100 transition-opacity flex-shrink-0 ml-2">
              <button @click.stop="deleteProject(project)" class="p-1.5 hover:bg-red-50 rounded-lg" title="删除">
                <svg class="w-4 h-4 text-red-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                </svg>
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- Empty State -->
      <div v-if="projectStore.projects.length === 0" class="flex flex-col items-center justify-center py-24">
        <div class="w-20 h-20 bg-primary-50 rounded-2xl flex items-center justify-center mb-4">
          <svg class="w-10 h-10 text-primary-300" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z" />
          </svg>
        </div>
        <p class="text-gray-500 text-lg font-medium">暂无项目</p>
        <p class="text-sm text-gray-400 mt-1">创建一个项目来开始管理工作</p>
        <button @click="showNewProjectModal = true" class="btn-primary mt-4">创建第一个项目</button>
      </div>
    </main>

    <!-- New Project Modal -->
    <Teleport to="body">
      <div v-if="showNewProjectModal" class="fixed inset-0 bg-black/40 flex items-center justify-center z-50 modal-backdrop" @click.self="showNewProjectModal = false">
        <div class="bg-white rounded-xl p-6 w-[480px] shadow-xl modal-content">
          <h2 class="text-lg font-bold text-[#333] mb-4">新建项目</h2>
          <div class="space-y-4">
            <div>
              <label class="block text-sm font-medium text-gray-700 mb-1">项目名称</label>
              <input v-model="newProjectName" type="text" class="input-field" placeholder="输入项目名称" @keyup.enter="createProject" />
            </div>
            <div>
              <label class="block text-sm font-medium text-gray-700 mb-1">项目描述</label>
              <textarea v-model="newProjectDesc" class="input-field resize-none" rows="3" placeholder="输入项目描述（可选）"></textarea>
            </div>
          </div>
          <div class="flex justify-end gap-3 mt-6">
            <button @click="showNewProjectModal = false" class="btn-secondary">取消</button>
            <button @click="createProject" class="btn-primary">创建</button>
          </div>
        </div>
      </div>
    </Teleport>

    <!-- Edit Project Modal -->
    <Teleport to="body">
      <div v-if="showEditModal" class="fixed inset-0 bg-black/40 flex items-center justify-center z-50 modal-backdrop" @click.self="showEditModal = false">
        <div class="bg-white rounded-xl p-6 w-[480px] shadow-xl modal-content">
          <h2 class="text-lg font-bold text-[#333] mb-4">编辑项目</h2>
          <div class="space-y-4">
            <div>
              <label class="block text-sm font-medium text-gray-700 mb-1">项目名称</label>
              <input v-model="newProjectName" type="text" class="input-field" @keyup.enter="saveEdit" />
            </div>
            <div>
              <label class="block text-sm font-medium text-gray-700 mb-1">项目描述</label>
              <textarea v-model="newProjectDesc" class="input-field resize-none" rows="3"></textarea>
            </div>
          </div>
          <div class="flex justify-end gap-3 mt-6">
            <button @click="showEditModal = false" class="btn-secondary">取消</button>
            <button @click="saveEdit" class="btn-primary">保存</button>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>
