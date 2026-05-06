<script setup lang="ts">
import { ref, computed } from 'vue'
import { useRoute } from 'vue-router'
import { useProjectStore } from '../stores/project'
import { useTaskStore } from '../stores/task'
import { useSprintStore } from '../stores/sprint'
import { useMemberStore } from '../stores/member'
import { invoke } from '@tauri-apps/api/core'
import VChart from 'vue-echarts'
import { use } from 'echarts/core'
import { CanvasRenderer } from 'echarts/renderers'
import { PieChart, BarChart, LineChart } from 'echarts/charts'
import { TitleComponent, TooltipComponent, LegendComponent, GridComponent } from 'echarts/components'

use([CanvasRenderer, PieChart, BarChart, LineChart, TitleComponent, TooltipComponent, LegendComponent, GridComponent])

const route = useRoute()
const projectStore = useProjectStore()
const taskStore = useTaskStore()
const sprintStore = useSprintStore()
const memberStore = useMemberStore()

const projectId = computed(() => route.params.id as string)
const reportStatus = ref('')

const taskDistributionOption = computed(() => {
  const tasks = taskStore.tasks
  return {
    title: { text: '任务状态分布', left: 'center', textStyle: { fontSize: 14, fontWeight: 'bold', color: '#333' } },
    tooltip: { trigger: 'item', formatter: '{b}: {c} ({d}%)' },
    legend: { bottom: 10, left: 'center', textStyle: { fontSize: 12 } },
    series: [{
      type: 'pie', radius: ['40%', '70%'], avoidLabelOverlap: false,
      itemStyle: { borderRadius: 6, borderColor: '#fff', borderWidth: 2 },
      label: { show: true, formatter: '{b}: {c}', fontSize: 12 },
      data: [
        { value: tasks.filter(t => t.status === 'todo').length, name: '待办', itemStyle: { color: '#9CA3AF' } },
        { value: tasks.filter(t => t.status === 'in_progress').length, name: '进行中', itemStyle: { color: '#2E75B6' } },
        { value: tasks.filter(t => t.status === 'review').length, name: '审核', itemStyle: { color: '#F59E0B' } },
        { value: tasks.filter(t => t.status === 'done').length, name: '已完成', itemStyle: { color: '#10B981' } }
      ]
    }]
  }
})

const priorityDistributionOption = computed(() => {
  const tasks = taskStore.tasks
  return {
    title: { text: '优先级分布', left: 'center', textStyle: { fontSize: 14, fontWeight: 'bold', color: '#333' } },
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' } },
    grid: { left: '3%', right: '4%', bottom: '3%', top: '20%', containLabel: true },
    xAxis: { type: 'category', data: ['低', '中', '高', '紧急'], axisLine: { lineStyle: { color: '#e5e7eb' } }, axisLabel: { color: '#6b7280' } },
    yAxis: { type: 'value', axisLine: { show: false }, splitLine: { lineStyle: { color: '#f3f4f6' } }, axisLabel: { color: '#6b7280' } },
    series: [{
      type: 'bar', barWidth: '50%',
      itemStyle: { borderRadius: [4, 4, 0, 0] },
      data: [
        { value: tasks.filter(t => t.priority === 'low').length, itemStyle: { color: '#9CA3AF' } },
        { value: tasks.filter(t => t.priority === 'medium').length, itemStyle: { color: '#2E75B6' } },
        { value: tasks.filter(t => t.priority === 'high').length, itemStyle: { color: '#ED7D31' } },
        { value: tasks.filter(t => t.priority === 'critical').length, itemStyle: { color: '#EF4444' } }
      ]
    }]
  }
})

const typeDistributionOption = computed(() => {
  const tasks = taskStore.tasks
  return {
    title: { text: '任务类型分布', left: 'center', textStyle: { fontSize: 14, fontWeight: 'bold', color: '#333' } },
    tooltip: { trigger: 'item', formatter: '{b}: {c} ({d}%)' },
    legend: { bottom: 10, left: 'center', textStyle: { fontSize: 12 } },
    series: [{
      type: 'pie', radius: ['40%', '70%'], avoidLabelOverlap: false,
      itemStyle: { borderRadius: 6, borderColor: '#fff', borderWidth: 2 },
      label: { show: true, formatter: '{b}: {c}', fontSize: 12 },
      data: [
        { value: tasks.filter(t => t.task_type === 'epic').length, name: 'Epic', itemStyle: { color: '#8B5CF6' } },
        { value: tasks.filter(t => t.task_type === 'story').length, name: 'Story', itemStyle: { color: '#10B981' } },
        { value: tasks.filter(t => t.task_type === 'task').length, name: 'Task', itemStyle: { color: '#2E75B6' } }
      ]
    }]
  }
})

const assigneeDistributionOption = computed(() => {
  const tasks = taskStore.tasks
  const assigneeData: Record<string, number> = {}
  tasks.forEach(t => {
    const name = t.assignee_id ? memberStore.getMemberById(t.assignee_id)?.name || '未知' : '未分配'
    assigneeData[name] = (assigneeData[name] || 0) + 1
  })
  return {
    title: { text: '成员任务分布', left: 'center', textStyle: { fontSize: 14, fontWeight: 'bold', color: '#333' } },
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' } },
    grid: { left: '3%', right: '4%', bottom: '3%', top: '20%', containLabel: true },
    xAxis: { type: 'category', data: Object.keys(assigneeData), axisLine: { lineStyle: { color: '#e5e7eb' } }, axisLabel: { color: '#6b7280', rotate: Object.keys(assigneeData).length > 5 ? 30 : 0 } },
    yAxis: { type: 'value', axisLine: { show: false }, splitLine: { lineStyle: { color: '#f3f4f6' } }, axisLabel: { color: '#6b7280' } },
    series: [{ type: 'bar', data: Object.values(assigneeData), barWidth: '40%', itemStyle: { color: '#2E75B6', borderRadius: [4, 4, 0, 0] } }]
  }
})

const burndownOption = computed(() => {
  if (!sprintStore.stats) return null
  const total = sprintStore.stats.total_story_points
  const completed = sprintStore.stats.completed_story_points
  const remaining = total - completed
  const ideal = [total, total * 0.75, total * 0.5, total * 0.25, 0]
  const actual = [total, total - completed * 0.3, total - completed * 0.6, total - completed * 0.9, remaining]
  return {
    title: { text: 'Sprint 燃尽图', left: 'center', textStyle: { fontSize: 14, fontWeight: 'bold', color: '#333' } },
    tooltip: { trigger: 'axis' },
    legend: { bottom: 10, left: 'center', data: ['理想', '实际'], textStyle: { fontSize: 12 } },
    grid: { left: '3%', right: '4%', bottom: '15%', top: '20%', containLabel: true },
    xAxis: { type: 'category', data: ['第1天', '第2天', '第3天', '第4天', '第5天'], axisLine: { lineStyle: { color: '#e5e7eb' } }, axisLabel: { color: '#6b7280' } },
    yAxis: { type: 'value', name: '剩余故事点', axisLine: { show: false }, splitLine: { lineStyle: { color: '#f3f4f6' } }, axisLabel: { color: '#6b7280' }, nameTextStyle: { color: '#6b7280' } },
    series: [
      { name: '理想', type: 'line', data: ideal, smooth: true, lineStyle: { type: 'dashed', color: '#9CA3AF' }, itemStyle: { color: '#9CA3AF' } },
      { name: '实际', type: 'line', data: actual, smooth: true, areaStyle: { color: 'rgba(46, 117, 182, 0.1)' }, itemStyle: { color: '#2E75B6' } }
    ]
  }
})

const stats = computed(() => {
  const tasks = taskStore.tasks
  const total = tasks.length
  const completed = tasks.filter(t => t.status === 'done').length
  return {
    totalTasks: total, completedTasks: completed, pendingTasks: total - completed,
    completionRate: total > 0 ? Math.round((completed / total) * 100) : 0,
    activeSprints: sprintStore.sprints.filter(s => s.status === 'active').length,
    teamMembers: memberStore.getMembersForProject(projectId.value).length
  }
})

async function exportWeeklyReport() {
  reportStatus.value = '生成中...'
  try {
    const md = await invoke<string>('generate_weekly_report', { projectId: projectId.value })
    const blob = new Blob([md], { type: 'text/markdown' })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = `周报-${new Date().toISOString().split('T')[0]}.md`
    document.body.appendChild(a)
    a.click()
    document.body.removeChild(a)
    URL.revokeObjectURL(url)
    reportStatus.value = '✓ 导出成功！'
    setTimeout(() => reportStatus.value = '', 3000)
  } catch (e) {
    reportStatus.value = `✗ 导出失败: ${e}`
  }
}
</script>

<template>
  <div class="h-full overflow-auto p-6">
    <header class="mb-6">
      <div class="flex items-center justify-between">
        <div>
          <h1 class="text-xl font-bold text-[#333]">仪表盘</h1>
          <p class="text-gray-500 text-sm mt-1">查看项目进度和团队绩效</p>
        </div>
        <button @click="exportWeeklyReport" class="btn-secondary flex items-center gap-2">
          <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 10v6m0 0l-3-3m3 3l3-3m2 8H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" /></svg>
          导出周报
        </button>
      </div>
      <p v-if="reportStatus" class="text-sm mt-1" :class="{ 'text-green-600': reportStatus.includes('✓'), 'text-red-600': reportStatus.includes('✗'), 'text-gray-500': !reportStatus.includes('✓') && !reportStatus.includes('✗') }">{{ reportStatus }}</p>
    </header>

    <div class="grid grid-cols-5 gap-4 mb-6">
      <div class="card p-4"><div class="text-gray-500 text-xs font-medium">总任务</div><div class="text-2xl font-bold text-[#333] mt-1">{{ stats.totalTasks }}</div></div>
      <div class="card p-4"><div class="text-gray-500 text-xs font-medium">已完成</div><div class="text-2xl font-bold text-green-600 mt-1">{{ stats.completedTasks }}</div></div>
      <div class="card p-4"><div class="text-gray-500 text-xs font-medium">待完成</div><div class="text-2xl font-bold text-primary-500 mt-1">{{ stats.pendingTasks }}</div></div>
      <div class="card p-4"><div class="text-gray-500 text-xs font-medium">完成率</div><div class="text-2xl font-bold text-accent-500 mt-1">{{ stats.completionRate }}%</div></div>
      <div class="card p-4"><div class="text-gray-500 text-xs font-medium">活跃Sprint</div><div class="text-2xl font-bold text-[#333] mt-1">{{ stats.activeSprints }}</div></div>
    </div>

    <div class="grid grid-cols-2 gap-6">
      <div class="card p-4"><v-chart class="h-72" :option="taskDistributionOption" autoresize /></div>
      <div class="card p-4"><v-chart class="h-72" :option="priorityDistributionOption" autoresize /></div>
    </div>

    <div class="grid grid-cols-2 gap-6 mt-6">
      <div class="card p-4"><v-chart class="h-72" :option="typeDistributionOption" autoresize /></div>
      <div class="card p-4"><v-chart class="h-72" :option="assigneeDistributionOption" autoresize /></div>
    </div>

    <div class="mt-6">
      <div v-if="burndownOption" class="card p-4"><v-chart class="h-72" :option="burndownOption" autoresize /></div>
      <div v-else class="card p-4 flex items-center justify-center h-72">
        <div class="text-center">
          <svg class="w-12 h-12 mx-auto text-gray-200" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 19v-6a2 2 0 00-2-2H5a2 2 0 00-2 2v6a2 2 0 002 2h2a2 2 0 002-2zm0 0V9a2 2 0 012-2h2a2 2 0 012 2v10m-6 0a2 2 0 002 2h2a2 2 0 002-2m0 0V5a2 2 0 012-2h2a2 2 0 012 2v14a2 2 0 01-2 2h-2a2 2 0 01-2-2z" /></svg>
          <p class="text-gray-400 mt-2 text-sm">激活一个Sprint以查看燃尽图</p>
        </div>
      </div>
    </div>
  </div>
</template>
