<script setup lang="ts">
import { computed } from 'vue'
import { useProjectStore } from '../stores/project'
import { useTaskStore } from '../stores/task'
import { useMemberStore } from '../stores/member'
import { useSprintStore } from '../stores/sprint'

const projectStore = useProjectStore()
const taskStore = useTaskStore()
const memberStore = useMemberStore()
const sprintStore = useSprintStore()

const stats = computed(() => {
  const tasks = taskStore.tasks
  return {
    total: tasks.length,
    todo: tasks.filter(t => t.status === 'todo').length,
    inProgress: tasks.filter(t => t.status === 'in_progress').length,
    review: tasks.filter(t => t.status === 'review').length,
    done: tasks.filter(t => t.status === 'done').length,
    completionRate: tasks.length > 0
      ? Math.round((tasks.filter(t => t.status === 'done').length / tasks.length) * 100)
      : 0
  }
})

const recentTasks = computed(() => taskStore.tasks.slice(0, 6))

function getPriorityColor(priority: string) {
  const colors: Record<string, string> = {
    low: 'bg-gray-100 text-gray-600',
    medium: 'bg-blue-100 text-blue-700',
    high: 'bg-orange-100 text-orange-700',
    critical: 'bg-red-100 text-red-700'
  }
  return colors[priority] || colors.medium
}

function getPriorityLabel(priority: string) {
  const labels: Record<string, string> = { low: '低', medium: '中', high: '高', critical: '紧急' }
  return labels[priority] || priority
}

function getStatusDot(status: string) {
  const dots: Record<string, string> = {
    todo: 'bg-gray-400',
    in_progress: 'bg-primary-500',
    review: 'bg-yellow-500',
    done: 'bg-green-500'
  }
  return dots[status] || 'bg-gray-400'
}

function getTypeLabel(type: string) {
  const labels: Record<string, string> = { epic: 'Epic', story: 'Story', task: 'Task' }
  return labels[type] || type
}

function getTypeBadge(type: string) {
  const classes: Record<string, string> = {
    epic: 'bg-purple-100 text-purple-700',
    story: 'bg-green-100 text-green-700',
    task: 'bg-blue-100 text-blue-700'
  }
  return classes[type] || classes.task
}

function getMemberName(assigneeId?: string) {
  if (!assigneeId) return '未分配'
  return memberStore.getMemberById(assigneeId)?.name || '未知'
}

function formatDate(dateStr: string) {
  return new Date(dateStr).toLocaleDateString('zh-CN', { month: 'short', day: 'numeric' })
}
</script>

<template>
  <div class="h-full overflow-auto p-6">
    <header class="mb-6">
      <h1 class="text-xl font-bold text-[#333]">项目概览</h1>
      <p class="text-gray-500 text-sm mt-1">查看项目进度和统计</p>
    </header>

    <!-- Stats Cards -->
    <div class="grid grid-cols-5 gap-4 mb-6">
      <div class="card p-4">
        <div class="text-gray-500 text-xs font-medium">任务总数</div>
        <div class="text-2xl font-bold text-[#333] mt-1">{{ stats.total }}</div>
      </div>
      <div class="card p-4">
        <div class="text-gray-500 text-xs font-medium">待办</div>
        <div class="text-2xl font-bold text-gray-500 mt-1">{{ stats.todo }}</div>
      </div>
      <div class="card p-4">
        <div class="text-gray-500 text-xs font-medium">进行中</div>
        <div class="text-2xl font-bold text-primary-500 mt-1">{{ stats.inProgress }}</div>
      </div>
      <div class="card p-4">
        <div class="text-gray-500 text-xs font-medium">审核中</div>
        <div class="text-2xl font-bold text-yellow-500 mt-1">{{ stats.review }}</div>
      </div>
      <div class="card p-4">
        <div class="text-gray-500 text-xs font-medium">完成率</div>
        <div class="text-2xl font-bold text-green-600 mt-1">{{ stats.completionRate }}%</div>
      </div>
    </div>

    <div class="grid grid-cols-3 gap-6">
      <!-- Recent Tasks -->
      <div class="col-span-2">
        <h2 class="font-semibold text-[#333] mb-3 text-base">最近任务</h2>
        <div class="card">
          <div
            v-for="task in recentTasks"
            :key="task.id"
            class="p-3 flex items-center justify-between border-b border-gray-50 last:border-b-0 hover:bg-gray-50 transition-colors"
          >
            <div class="flex items-center gap-3 min-w-0 flex-1">
              <span class="w-2 h-2 rounded-full flex-shrink-0" :class="getStatusDot(task.status)"></span>
              <span class="text-sm text-gray-700 truncate">{{ task.title }}</span>
              <span class="badge flex-shrink-0" :class="getTypeBadge(task.task_type)">{{ getTypeLabel(task.task_type) }}</span>
            </div>
            <div class="flex items-center gap-2 flex-shrink-0 ml-2">
              <span class="badge" :class="getPriorityColor(task.priority)">{{ getPriorityLabel(task.priority) }}</span>
              <span class="text-xs text-gray-400">{{ getMemberName(task.assignee_id) }}</span>
            </div>
          </div>
          <div v-if="recentTasks.length === 0" class="p-8 text-center text-gray-400 text-sm">
            暂无任务，前往看板创建
          </div>
        </div>
      </div>

      <!-- Quick Stats -->
      <div>
        <h2 class="font-semibold text-[#333] mb-3 text-base">任务分布</h2>
        <div class="card p-4 space-y-3">
          <div class="flex items-center gap-3">
            <span class="w-3 h-3 rounded-full bg-gray-400"></span>
            <span class="text-sm text-gray-600 flex-1">待办</span>
            <span class="text-sm font-semibold text-gray-800">{{ stats.todo }}</span>
          </div>
          <div class="flex items-center gap-3">
            <span class="w-3 h-3 rounded-full bg-primary-500"></span>
            <span class="text-sm text-gray-600 flex-1">进行中</span>
            <span class="text-sm font-semibold text-gray-800">{{ stats.inProgress }}</span>
          </div>
          <div class="flex items-center gap-3">
            <span class="w-3 h-3 rounded-full bg-yellow-500"></span>
            <span class="text-sm text-gray-600 flex-1">审核</span>
            <span class="text-sm font-semibold text-gray-800">{{ stats.review }}</span>
          </div>
          <div class="flex items-center gap-3">
            <span class="w-3 h-3 rounded-full bg-green-500"></span>
            <span class="text-sm text-gray-600 flex-1">完成</span>
            <span class="text-sm font-semibold text-gray-800">{{ stats.done }}</span>
          </div>
          <div class="mt-3">
            <div class="h-2 bg-gray-100 rounded-full overflow-hidden flex">
              <div class="h-full bg-gray-400 transition-all" :style="{ width: `${stats.total ? (stats.todo / stats.total) * 100 : 0}%` }"></div>
              <div class="h-full bg-primary-500 transition-all" :style="{ width: `${stats.total ? (stats.inProgress / stats.total) * 100 : 0}%` }"></div>
              <div class="h-full bg-yellow-500 transition-all" :style="{ width: `${stats.total ? (stats.review / stats.total) * 100 : 0}%` }"></div>
              <div class="h-full bg-green-500 transition-all" :style="{ width: `${stats.total ? (stats.done / stats.total) * 100 : 0}%` }"></div>
            </div>
          </div>
        </div>

        <h2 class="font-semibold text-[#333] mb-3 mt-6 text-base">团队概况</h2>
        <div class="card p-4 space-y-2">
          <div class="flex justify-between text-sm">
            <span class="text-gray-500">团队成员</span>
            <span class="font-semibold text-[#333]">{{ memberStore.getMembersForProject(projectStore.currentProjectId || '').length }} 人</span>
          </div>
          <div class="flex justify-between text-sm">
            <span class="text-gray-500">活跃 Sprint</span>
            <span class="font-semibold text-[#333]">{{ sprintStore.sprints.filter(s => s.status === 'active').length }} 个</span>
          </div>
          <div class="flex justify-between text-sm">
            <span class="text-gray-500">Epic</span>
            <span class="font-semibold text-[#333]">{{ taskStore.tasks.filter(t => t.task_type === 'epic').length }} 个</span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
