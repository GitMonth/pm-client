<script setup lang="ts">
import { onMounted, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useProjectStore } from '../stores/project'
import { useTaskStore } from '../stores/task'
import { useMemberStore } from '../stores/member'
import { useSprintStore } from '../stores/sprint'

const route = useRoute()
const router = useRouter()
const projectStore = useProjectStore()
const taskStore = useTaskStore()
const memberStore = useMemberStore()
const sprintStore = useSprintStore()

const projectId = route.params.id as string

onMounted(async () => {
  if (!projectStore.currentProject || projectStore.currentProjectId !== projectId) {
    projectStore.selectProject(projectId)
    await projectStore.fetchProjects()
  }
  await Promise.all([
    taskStore.fetchTasks(projectId),
    memberStore.fetchMembersByProject(projectId),
    sprintStore.fetchSprintsByProject(projectId)
  ])
})

watch(() => route.params.id, async (newId) => {
  if (newId && newId !== projectStore.currentProjectId) {
    projectStore.selectProject(newId as string)
    await Promise.all([
      taskStore.fetchTasks(newId as string),
      memberStore.fetchMembersByProject(newId as string),
      sprintStore.fetchSprintsByProject(newId as string)
    ])
  }
})

function goBack() {
  router.push('/')
}

const navItems = [
  { path: '', name: '概览', icon: 'M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6' },
  { path: 'kanban', name: '看板', icon: 'M9 17V7m0 10a2 2 0 01-2 2H5a2 2 0 01-2-2V7a2 2 0 012-2h2a2 2 0 012 2m0 10a2 2 0 002 2h2a2 2 0 002-2M9 7a2 2 0 012-2h2a2 2 0 012 2m0 10V7m0 10a2 2 0 002 2h2a2 2 0 002-2V7a2 2 0 00-2-2h-2a2 2 0 00-2 2' },
  { path: 'members', name: '成员', icon: 'M12 4.354a4 4 0 110 5.292M15 21H3v-1a6 6 0 0112 0v1zm0 0h6v-1a6 6 0 00-9-5.197M13 7a4 4 0 11-8 0 4 4 0 018 0z' },
  { path: 'sprints', name: 'Sprint', icon: 'M13 10V3L4 14h7v7l9-11h-7z' },
  { path: 'dashboard', name: '仪表盘', icon: 'M9 19v-6a2 2 0 00-2-2H5a2 2 0 00-2 2v6a2 2 0 002 2h2a2 2 0 002-2zm0 0V9a2 2 0 012-2h2a2 2 0 012 2v10m-6 0a2 2 0 002 2h2a2 2 0 002-2m0 0V5a2 2 0 012-2h2a2 2 0 012 2v14a2 2 0 01-2 2h-2a2 2 0 01-2-2z' },
]

function getNavPath(itemPath: string) {
  return itemPath ? `/projects/${projectId}/${itemPath}` : `/projects/${projectId}`
}

function isActive(itemPath: string) {
  if (itemPath === '') {
    return route.path === `/projects/${projectId}` || route.path === `/projects/${projectId}/`
  }
  return route.path.endsWith(itemPath)
}
</script>

<template>
  <div class="h-full flex">
    <!-- Project Sidebar -->
    <aside class="w-[220px] bg-white border-r border-gray-200 flex flex-col flex-shrink-0">
      <div class="p-4 border-b border-gray-100">
        <button @click="goBack" class="flex items-center gap-1 text-xs text-gray-400 hover:text-gray-600 mb-2 transition-colors">
          <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7" />
          </svg>
          返回项目列表
        </button>
        <h1 class="text-base font-bold text-[#333] truncate">{{ projectStore.currentProject?.name || '加载中...' }}</h1>
        <p class="text-xs text-gray-400 mt-1 line-clamp-1">{{ projectStore.currentProject?.description || '' }}</p>
      </div>

      <nav class="flex-1 p-3 space-y-1">
        <router-link
          v-for="item in navItems"
          :key="item.path"
          :to="getNavPath(item.path)"
          class="sidebar-item"
          :class="{ active: isActive(item.path) }"
        >
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" :d="item.icon" />
          </svg>
          <span>{{ item.name }}</span>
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

    <!-- Content Area -->
    <main class="flex-1 bg-[#F5F5F5] overflow-hidden">
      <RouterView />
    </main>
  </div>
</template>
