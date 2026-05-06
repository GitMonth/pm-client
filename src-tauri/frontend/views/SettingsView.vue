<script setup lang="ts">
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useProjectStore } from '../stores/project'

const projectStore = useProjectStore()

const exportStatus = ref('')
const importStatus = ref('')
const csvExportStatus = ref('')
const showImportConfirm = ref(false)
const importJson = ref('')

async function exportData() {
  try {
    exportStatus.value = '导出中...'
    const jsonData = await invoke<string>('export_data')
    const blob = new Blob([jsonData], { type: 'application/json' })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = `pm-client-export-${new Date().toISOString().split('T')[0]}.json`
    document.body.appendChild(a)
    a.click()
    document.body.removeChild(a)
    URL.revokeObjectURL(url)
    exportStatus.value = '✓ 导出成功！'
    setTimeout(() => exportStatus.value = '', 3000)
  } catch (e) {
    exportStatus.value = `✗ 导出失败: ${e}`
  }
}

async function exportCsv() {
  const projectId = projectStore.currentProjectId
  if (!projectId) {
    csvExportStatus.value = '✗ 请先选择项目'
    return
  }
  try {
    csvExportStatus.value = '导出中...'
    const csv = await invoke<string>('export_tasks_csv', { projectId })
    const bom = '\uFEFF'
    const blob = new Blob([bom + csv], { type: 'text/csv;charset=utf-8' })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = `tasks-export-${new Date().toISOString().split('T')[0]}.csv`
    document.body.appendChild(a)
    a.click()
    document.body.removeChild(a)
    URL.revokeObjectURL(url)
    csvExportStatus.value = '✓ 导出成功！'
    setTimeout(() => csvExportStatus.value = '', 3000)
  } catch (e) {
    csvExportStatus.value = `✗ 导出失败: ${e}`
  }
}

function openImportModal() {
  importJson.value = ''
  importStatus.value = ''
  showImportConfirm.value = true
}

async function importData() {
  if (!importJson.value.trim()) { importStatus.value = '请输入导入数据'; return }
  try {
    importStatus.value = '导入中...'
    await invoke('import_data', { jsonData: importJson.value })
    importStatus.value = '✓ 导入成功！'
    setTimeout(() => { showImportConfirm.value = false; importStatus.value = '' }, 1500)
  } catch (e) {
    importStatus.value = `✗ 导入失败: ${e}`
  }
}

function handleFileSelect(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return
  const reader = new FileReader()
  reader.onload = (e) => { importJson.value = e.target?.result as string || '' }
  reader.readAsText(file)
}
</script>

<template>
  <div class="h-full flex">
    <aside class="w-[220px] bg-white border-r border-gray-200 flex flex-col flex-shrink-0">
      <div class="p-5 border-b border-gray-100">
        <h1 class="text-lg font-bold text-primary-500">📋 PM Client</h1>
        <p class="text-xs text-gray-400 mt-1">轻量级 · 可离线 · 简洁高效</p>
      </div>
      <nav class="flex-1 p-3 space-y-1">
        <router-link to="/" class="sidebar-item">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" /></svg>
          <span>项目列表</span>
        </router-link>
      </nav>
    </aside>

    <main class="flex-1 bg-[#F5F5F5] overflow-auto p-6">
      <header class="mb-6">
        <h1 class="text-xl font-bold text-[#333]">设置</h1>
        <p class="text-gray-500 text-sm mt-1">配置应用选项</p>
      </header>

      <div class="max-w-2xl space-y-6">
        <div class="card p-6">
          <h2 class="text-base font-semibold text-[#333] mb-4">数据管理</h2>
          <div class="space-y-4">
            <div class="flex items-center justify-between p-4 bg-gray-50 rounded-lg">
              <div><h3 class="font-medium text-[#333] text-sm">导出 JSON 数据</h3><p class="text-xs text-gray-400 mt-1">将所有项目数据导出为 JSON 文件</p></div>
              <div class="flex items-center gap-3">
                <span v-if="exportStatus" class="text-sm" :class="{ 'text-green-600': exportStatus.includes('✓'), 'text-red-600': exportStatus.includes('✗'), 'text-gray-500': !exportStatus.includes('✓') && !exportStatus.includes('✗') }">{{ exportStatus }}</span>
                <button @click="exportData" class="btn-primary text-sm">导出</button>
              </div>
            </div>
            <div class="flex items-center justify-between p-4 bg-gray-50 rounded-lg">
              <div><h3 class="font-medium text-[#333] text-sm">导出 CSV</h3><p class="text-xs text-gray-400 mt-1">将当前项目任务导出为 CSV 文件</p></div>
              <div class="flex items-center gap-3">
                <span v-if="csvExportStatus" class="text-sm" :class="{ 'text-green-600': csvExportStatus.includes('✓'), 'text-red-600': csvExportStatus.includes('✗'), 'text-gray-500': !csvExportStatus.includes('✓') && !csvExportStatus.includes('✗') }">{{ csvExportStatus }}</span>
                <button @click="exportCsv" class="btn-primary text-sm">导出</button>
              </div>
            </div>
            <div class="flex items-center justify-between p-4 bg-gray-50 rounded-lg">
              <div><h3 class="font-medium text-[#333] text-sm">导入数据</h3><p class="text-xs text-gray-400 mt-1">从 JSON 文件导入项目数据</p></div>
              <button @click="openImportModal" class="btn-secondary text-sm">导入</button>
            </div>
          </div>
        </div>

        <div class="card p-6">
          <h2 class="text-base font-semibold text-[#333] mb-4">关于</h2>
          <div class="space-y-2 text-sm text-gray-600">
            <div class="flex justify-between py-1"><span class="text-gray-400">应用名称</span><span class="font-medium text-[#333]">轻量级项目管理客户端</span></div>
            <div class="flex justify-between py-1"><span class="text-gray-400">版本</span><span class="font-medium text-[#333]">1.0.0</span></div>
            <div class="flex justify-between py-1"><span class="text-gray-400">技术栈</span><span class="font-medium text-[#333]">Tauri 2.x + Vue 3 + SQLite</span></div>
            <div class="flex justify-between py-1"><span class="text-gray-400">适用场景</span><span class="font-medium text-[#333]">5~20人团队</span></div>
          </div>
        </div>

        <div class="card p-6">
          <h2 class="text-base font-semibold text-[#333] mb-4">功能特性</h2>
          <div class="grid grid-cols-2 gap-3">
            <div v-for="feature in ['看板视图与拖拽排序', 'Sprint 生命周期管理', '任务类型 (Epic/Story/Task)', '任务搜索与过滤', '任务评论', 'JSON/CSV 导入导出', '数据统计与燃尽图', '周报 Markdown 导出', '本地离线运行', '数据安全可控']" :key="feature" class="flex items-center gap-2 text-sm text-gray-600">
              <div class="w-5 h-5 bg-green-100 rounded flex items-center justify-center flex-shrink-0">
                <svg class="w-3 h-3 text-green-600" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7" /></svg>
              </div>
              {{ feature }}
            </div>
          </div>
        </div>
      </div>

      <!-- Import Modal -->
      <Teleport to="body">
        <div v-if="showImportConfirm" class="fixed inset-0 bg-black/40 flex items-center justify-center z-50 modal-backdrop" @click.self="showImportConfirm = false">
          <div class="bg-white rounded-xl p-6 w-[600px] shadow-xl modal-content">
            <h2 class="text-lg font-bold text-[#333] mb-4">导入数据</h2>
            <div class="space-y-4">
              <div><label class="block text-sm font-medium text-gray-700 mb-1">选择文件</label><input type="file" accept=".json" class="input-field" @change="handleFileSelect" /></div>
              <div><label class="block text-sm font-medium text-gray-700 mb-1">或者粘贴 JSON 数据</label><textarea v-model="importJson" class="input-field resize-none font-mono text-xs" rows="8" placeholder='{"version": "1.0", ...}'></textarea></div>
              <div class="flex items-center gap-2 text-sm text-yellow-600 bg-yellow-50 px-3 py-2 rounded-lg">
                <svg class="w-4 h-4 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-2.5L13.732 4c-.77-.833-1.964-.833-2.732 0L4.082 16.5c-.77.833.192 2.5 1.732 2.5z" /></svg>
                <span>导入会合并现有数据，如有重复将被覆盖</span>
              </div>
              <p v-if="importStatus" class="text-sm" :class="{ 'text-green-600': importStatus.includes('✓'), 'text-red-600': importStatus.includes('✗'), 'text-gray-500': !importStatus.includes('✓') && !importStatus.includes('✗') }">{{ importStatus }}</p>
            </div>
            <div class="flex justify-end gap-3 mt-6">
              <button @click="showImportConfirm = false" class="btn-secondary">取消</button>
              <button @click="importData" class="btn-primary">确认导入</button>
            </div>
          </div>
        </div>
      </Teleport>
    </main>
  </div>
</template>
