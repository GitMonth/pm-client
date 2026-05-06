<script setup lang="ts">
import { ref, computed } from 'vue'
import { useRoute } from 'vue-router'
import draggable from 'vuedraggable'
import { useProjectStore } from '../stores/project'
import { useTaskStore, type Task, type TaskStatus, type TaskPriority, type TaskType } from '../stores/task'
import { useMemberStore } from '../stores/member'
import { useSprintStore } from '../stores/sprint'

const route = useRoute()
const projectStore = useProjectStore()
const taskStore = useTaskStore()
const memberStore = useMemberStore()
const sprintStore = useSprintStore()

const showTaskModal = ref(false)
const showTaskDrawer = ref(false)
const editingTask = ref<Task | null>(null)
const selectedTask = ref<Task | null>(null)
const defaultStatus = ref<TaskStatus>('todo')
const selectedSprintId = ref<string>('')
const newComment = ref('')

const formData = ref({
  title: '',
  description: '',
  task_type: 'task' as TaskType,
  priority: 'medium' as TaskPriority,
  assignee_id: '',
  due_date: '',
  sprint_id: '',
  tags: ''
})

const columns: { status: TaskStatus; title: string; color: string }[] = [
  { status: 'todo', title: '待办', color: 'bg-gray-500' },
  { status: 'in_progress', title: '进行中', color: 'bg-primary-500' },
  { status: 'review', title: '审核', color: 'bg-yellow-500' },
  { status: 'done', title: '完成', color: 'bg-green-500' }
]

const filteredTasks = computed(() => {
  if (!selectedSprintId.value) return taskStore.tasks
  return taskStore.tasks.filter(t => t.sprint_id === selectedSprintId.value)
})

const getTasksByStatus = (status: TaskStatus) => {
  return filteredTasks.value.filter(t => t.status === status)
}

function openNewTaskModal(status: TaskStatus) {
  editingTask.value = null
  defaultStatus.value = status
  formData.value = {
    title: '', description: '', task_type: 'task', priority: 'medium',
    assignee_id: '', due_date: '', sprint_id: selectedSprintId.value, tags: ''
  }
  showTaskModal.value = true
}

function openEditModal(task: Task) {
  editingTask.value = task
  formData.value = {
    title: task.title, description: task.description || '', task_type: task.task_type,
    priority: task.priority, assignee_id: task.assignee_id || '',
    due_date: task.due_date || '', sprint_id: task.sprint_id || '', tags: task.tags || ''
  }
  showTaskModal.value = true
}

function openTaskDrawer(task: Task) {
  selectedTask.value = task
  showTaskDrawer.value = true
  taskStore.fetchComments(task.id)
}

async function saveTask() {
  if (!formData.value.title.trim() || !projectStore.currentProjectId) return
  try {
    if (editingTask.value) {
      await taskStore.updateTask({
        id: editingTask.value.id, title: formData.value.title,
        description: formData.value.description || undefined, task_type: formData.value.task_type,
        parent_id: editingTask.value.parent_id, status: editingTask.value.status,
        priority: formData.value.priority, assignee_id: formData.value.assignee_id || undefined,
        sprint_id: formData.value.sprint_id || undefined, due_date: formData.value.due_date || undefined,
        tags: formData.value.tags || undefined
      })
    } else {
      await taskStore.createTask({
        project_id: projectStore.currentProjectId, title: formData.value.title,
        description: formData.value.description || undefined, task_type: formData.value.task_type,
        status: defaultStatus.value, priority: formData.value.priority,
        assignee_id: formData.value.assignee_id || undefined, sprint_id: formData.value.sprint_id || undefined,
        due_date: formData.value.due_date || undefined, tags: formData.value.tags || undefined
      })
    }
    showTaskModal.value = false
  } catch (e) { console.error('保存任务失败:', e) }
}

async function handleTaskChange(event: any, newStatus: TaskStatus) {
  const taskId = event.item.dataset.taskId
  if (taskId) await taskStore.moveTask(taskId, newStatus)
}

async function deleteTask(task: Task) {
  if (confirm('确定要删除这个任务吗？')) {
    await taskStore.deleteTask(task.id)
    if (selectedTask.value?.id === task.id) showTaskDrawer.value = false
  }
}

async function addComment() {
  if (!newComment.value.trim() || !selectedTask.value) return
  await taskStore.createComment({ task_id: selectedTask.value.id, content: newComment.value.trim() })
  newComment.value = ''
}

function getMemberName(assigneeId?: string) {
  if (!assigneeId) return undefined
  return memberStore.getMemberById(assigneeId)?.name
}
function getMemberColor(assigneeId?: string) {
  if (!assigneeId) return '#9CA3AF'
  return memberStore.getMemberById(assigneeId)?.avatar_color ?? '#9CA3AF'
}
function getPriorityLabel(p: TaskPriority) { return ({ low: '低', medium: '中', high: '高', critical: '紧急' } as const)[p] }
function getPriorityBadgeClass(p: TaskPriority) {
  return ({ low: 'bg-gray-100 text-gray-600', medium: 'bg-blue-100 text-blue-700', high: 'bg-orange-100 text-orange-700', critical: 'bg-red-100 text-red-700' } as const)[p]
}
function getTypeLabel(t: TaskType) { return ({ epic: 'Epic', story: 'Story', task: 'Task' } as const)[t] }
function getTypeBadgeClass(t: TaskType) {
  return ({ epic: 'bg-purple-100 text-purple-700', story: 'bg-green-100 text-green-700', task: 'bg-blue-100 text-blue-700' } as const)[t]
}
</script>

<template>
  <div class="h-full flex flex-col p-6">
    <header class="mb-4">
      <div class="flex items-center justify-between">
        <div>
          <h1 class="text-xl font-bold text-[#333]">看板</h1>
          <p class="text-gray-500 text-sm mt-1">{{ projectStore.currentProject?.name || '' }}</p>
        </div>
        <div class="flex items-center gap-3">
          <select v-model="selectedSprintId" class="input-field w-44">
            <option value="">全部任务</option>
            <option v-for="sprint in sprintStore.sprints" :key="sprint.id" :value="sprint.id">{{ sprint.name }}</option>
          </select>
          <button @click="openNewTaskModal('todo')" class="btn-primary flex items-center gap-2">
            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" /></svg>
            新建任务
          </button>
        </div>
      </div>
    </header>

    <div class="flex-1 flex gap-4 overflow-x-auto pb-4">
      <div v-for="column in columns" :key="column.status" class="kanban-column flex-shrink-0 w-[280px]">
        <div class="flex items-center justify-between mb-3">
          <div class="flex items-center gap-2">
            <span class="w-3 h-3 rounded-full" :class="column.color"></span>
            <h3 class="font-semibold text-gray-700 text-sm">{{ column.title }}</h3>
            <span class="badge bg-gray-100 text-gray-500">{{ getTasksByStatus(column.status).length }}</span>
          </div>
          <button @click="openNewTaskModal(column.status)" class="p-1 hover:bg-gray-200 rounded transition-colors">
            <svg class="w-4 h-4 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" /></svg>
          </button>
        </div>
        <draggable :list="getTasksByStatus(column.status)" group="tasks" item-key="id"
          class="flex-1 space-y-2 min-h-[100px]" ghost-class="sortable-ghost" chosen-class="sortable-chosen" drag-class="sortable-drag"
          @change="(e: any) => e.add && handleTaskChange(e.add, column.status)">
          <template #item="{ element: task }">
            <div :data-task-id="task.id" class="task-card group" @click="openTaskDrawer(task)" @dblclick.stop="openEditModal(task)">
              <div class="flex items-start justify-between gap-2">
                <div class="flex items-center gap-1.5 flex-1 min-w-0">
                  <span class="badge text-[10px] flex-shrink-0" :class="getTypeBadgeClass(task.task_type)">{{ getTypeLabel(task.task_type) }}</span>
                  <h4 class="font-medium text-gray-800 text-sm leading-tight truncate">{{ task.title }}</h4>
                </div>
                <button @click.stop="deleteTask(task)" class="p-1 opacity-0 group-hover:opacity-100 hover:bg-red-100 rounded transition-all flex-shrink-0">
                  <svg class="w-3.5 h-3.5 text-red-400" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" /></svg>
                </button>
              </div>
              <p v-if="task.description" class="text-xs text-gray-400 mt-1.5 line-clamp-2">{{ task.description }}</p>
              <div class="flex items-center justify-between mt-3">
                <div class="flex items-center gap-2">
                  <span class="badge" :class="getPriorityBadgeClass(task.priority)">{{ getPriorityLabel(task.priority) }}</span>
                  <span v-if="getMemberName(task.assignee_id)" class="w-6 h-6 rounded-full flex items-center justify-center text-white text-xs font-bold"
                    :style="{ backgroundColor: getMemberColor(task.assignee_id) }" :title="getMemberName(task.assignee_id)">
                    {{ memberStore.getInitials(getMemberName(task.assignee_id) || '') }}
                  </span>
                </div>
                <span v-if="task.due_date" class="text-xs text-gray-400">{{ new Date(task.due_date).toLocaleDateString('zh-CN', { month: 'short', day: 'numeric' }) }}</span>
              </div>
            </div>
          </template>
        </draggable>
      </div>
    </div>

    <!-- Task Create/Edit Modal -->
    <Teleport to="body">
      <div v-if="showTaskModal" class="fixed inset-0 bg-black/40 flex items-center justify-center z-50 modal-backdrop" @click.self="showTaskModal = false">
        <div class="bg-white rounded-xl p-6 w-[560px] shadow-xl modal-content max-h-[80vh] overflow-y-auto">
          <h2 class="text-lg font-bold text-[#333] mb-4">{{ editingTask ? '编辑任务' : '新建任务' }}</h2>
          <div class="space-y-4">
            <div>
              <label class="block text-sm font-medium text-gray-700 mb-1">任务标题</label>
              <input v-model="formData.title" type="text" class="input-field" placeholder="输入任务标题" @keyup.enter="saveTask" />
            </div>
            <div>
              <label class="block text-sm font-medium text-gray-700 mb-1">描述</label>
              <textarea v-model="formData.description" class="input-field resize-none" rows="3" placeholder="输入任务描述（可选）"></textarea>
            </div>
            <div class="grid grid-cols-3 gap-4">
              <div>
                <label class="block text-sm font-medium text-gray-700 mb-1">类型</label>
                <select v-model="formData.task_type" class="input-field">
                  <option value="task">Task</option><option value="story">Story</option><option value="epic">Epic</option>
                </select>
              </div>
              <div>
                <label class="block text-sm font-medium text-gray-700 mb-1">优先级</label>
                <select v-model="formData.priority" class="input-field">
                  <option value="low">低</option><option value="medium">中</option><option value="high">高</option><option value="critical">紧急</option>
                </select>
              </div>
              <div>
                <label class="block text-sm font-medium text-gray-700 mb-1">负责人</label>
                <select v-model="formData.assignee_id" class="input-field">
                  <option value="">未分配</option>
                  <option v-for="member in memberStore.getMembersForProject(projectStore.currentProjectId || '')" :key="member.id" :value="member.id">{{ member.name }}</option>
                </select>
              </div>
            </div>
            <div class="grid grid-cols-2 gap-4">
              <div>
                <label class="block text-sm font-medium text-gray-700 mb-1">Sprint</label>
                <select v-model="formData.sprint_id" class="input-field">
                  <option value="">无</option>
                  <option v-for="sprint in sprintStore.sprints" :key="sprint.id" :value="sprint.id">{{ sprint.name }}</option>
                </select>
              </div>
              <div>
                <label class="block text-sm font-medium text-gray-700 mb-1">截止日期</label>
                <input v-model="formData.due_date" type="date" class="input-field" />
              </div>
            </div>
            <div>
              <label class="block text-sm font-medium text-gray-700 mb-1">标签（逗号分隔）</label>
              <input v-model="formData.tags" type="text" class="input-field" placeholder="例如：前端, 紧急" />
            </div>
          </div>
          <div class="flex justify-end gap-3 mt-6">
            <button @click="showTaskModal = false" class="btn-secondary">取消</button>
            <button @click="saveTask" class="btn-primary">保存</button>
          </div>
        </div>
      </div>
    </Teleport>

    <!-- Task Detail Drawer -->
    <Teleport to="body">
      <div v-if="showTaskDrawer && selectedTask" class="fixed inset-0 z-50">
        <div class="absolute inset-0 bg-black/20" @click="showTaskDrawer = false"></div>
        <div class="absolute right-0 top-0 bottom-0 w-[420px] bg-white shadow-xl overflow-y-auto" style="animation: slideInRight 0.2s ease-out">
          <div class="p-5">
            <div class="flex items-start justify-between mb-4">
              <div class="flex items-center gap-2">
                <span class="badge" :class="getTypeBadgeClass(selectedTask.task_type)">{{ getTypeLabel(selectedTask.task_type) }}</span>
                <span class="badge" :class="getPriorityBadgeClass(selectedTask.priority)">{{ getPriorityLabel(selectedTask.priority) }}</span>
              </div>
              <button @click="showTaskDrawer = false" class="p-1 hover:bg-gray-100 rounded-lg">
                <svg class="w-5 h-5 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" /></svg>
              </button>
            </div>
            <h2 class="text-lg font-bold text-[#333] mb-2">{{ selectedTask.title }}</h2>
            <p v-if="selectedTask.description" class="text-sm text-gray-600 mb-4 whitespace-pre-wrap">{{ selectedTask.description }}</p>
            <div class="space-y-3 text-sm">
              <div class="flex items-center justify-between">
                <span class="text-gray-500">状态</span>
                <span class="badge" :class="{
                  'bg-gray-100 text-gray-600': selectedTask.status === 'todo',
                  'bg-primary-100 text-primary-700': selectedTask.status === 'in_progress',
                  'bg-yellow-100 text-yellow-700': selectedTask.status === 'review',
                  'bg-green-100 text-green-700': selectedTask.status === 'done',
                }">{{ ({ todo: '待办', in_progress: '进行中', review: '审核', done: '完成' } as const)[selectedTask.status] }}</span>
              </div>
              <div class="flex items-center justify-between">
                <span class="text-gray-500">负责人</span>
                <span class="text-[#333]">{{ getMemberName(selectedTask.assignee_id) || '未分配' }}</span>
              </div>
              <div class="flex items-center justify-between">
                <span class="text-gray-500">截止日期</span>
                <span class="text-[#333]">{{ selectedTask.due_date || '无' }}</span>
              </div>
              <div v-if="selectedTask.tags" class="flex items-center justify-between">
                <span class="text-gray-500">标签</span>
                <div class="flex gap-1"><span v-for="tag in selectedTask.tags.split(',')" :key="tag" class="badge bg-gray-100 text-gray-600">{{ tag.trim() }}</span></div>
              </div>
            </div>
            <div class="flex gap-2 mt-5">
              <button @click="openEditModal(selectedTask); showTaskDrawer = false" class="btn-secondary flex-1 text-sm">编辑</button>
              <button @click="deleteTask(selectedTask)" class="btn-danger text-sm px-4">删除</button>
            </div>
            <!-- Comments -->
            <div class="mt-6 border-t border-gray-100 pt-4">
              <h3 class="font-semibold text-[#333] mb-3 text-sm">评论</h3>
              <div class="space-y-3">
                <div v-for="comment in taskStore.comments" :key="comment.id" class="bg-gray-50 rounded-lg p-3">
                  <div class="flex items-center justify-between mb-1">
                    <span class="text-xs text-gray-400">{{ new Date(comment.created_at).toLocaleString('zh-CN') }}</span>
                    <button @click="taskStore.deleteComment(comment.id)" class="text-xs text-red-400 hover:text-red-600">删除</button>
                  </div>
                  <p class="text-sm text-gray-700">{{ comment.content }}</p>
                </div>
                <div v-if="taskStore.comments.length === 0" class="text-sm text-gray-400 text-center py-2">暂无评论</div>
              </div>
              <div class="mt-3 flex gap-2">
                <input v-model="newComment" type="text" class="input-field flex-1" placeholder="添加评论..." @keyup.enter="addComment" />
                <button @click="addComment" class="btn-primary text-sm">发送</button>
              </div>
            </div>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<style scoped>
@keyframes slideInRight {
  from { transform: translateX(100%); }
  to { transform: translateX(0); }
}
</style>
