<script setup lang="ts">
import { ref, computed } from 'vue'
import { useRoute } from 'vue-router'
import { useMemberStore, type Member, type MemberRole } from '../stores/member'
import { useTaskStore } from '../stores/task'
import { useProjectStore } from '../stores/project'

const route = useRoute()
const memberStore = useMemberStore()
const taskStore = useTaskStore()
const projectStore = useProjectStore()

const projectId = computed(() => route.params.id as string)
const projectMembers = computed(() => memberStore.getMembersForProject(projectId.value))

const showMemberModal = ref(false)
const editingMember = ref<Member | null>(null)
const formData = ref({ name: '', email: '', role: 'member' as MemberRole })

const memberTaskCounts = computed(() => {
  const counts: Record<string, number> = {}
  taskStore.tasks.forEach(t => {
    if (t.assignee_id) counts[t.assignee_id] = (counts[t.assignee_id] || 0) + 1
  })
  return counts
})

function openNewMemberModal() {
  editingMember.value = null
  formData.value = { name: '', email: '', role: 'member' }
  showMemberModal.value = true
}

function openEditModal(member: Member) {
  editingMember.value = member
  formData.value = { name: member.name, email: member.email || '', role: member.role }
  showMemberModal.value = true
}

async function saveMember() {
  if (!formData.value.name.trim()) return
  try {
    if (editingMember.value) {
      await memberStore.updateMember(editingMember.value.id, formData.value.name, formData.value.role, formData.value.email || undefined)
    } else {
      await memberStore.createMember(projectId.value, formData.value.name, formData.value.email || undefined, formData.value.role)
    }
    showMemberModal.value = false
  } catch (e) { console.error('保存成员失败:', e) }
}

async function deleteMember(member: Member) {
  if (confirm(`确定要删除成员 "${member.name}" 吗？`)) {
    await memberStore.deleteMember(member.id)
  }
}

function getRoleLabel(role: MemberRole) { return role === 'admin' ? '管理员' : '成员' }
function getRoleBadgeClass(role: MemberRole) { return role === 'admin' ? 'bg-purple-100 text-purple-700' : 'bg-gray-100 text-gray-600' }
</script>

<template>
  <div class="h-full overflow-auto p-6">
    <header class="mb-6">
      <div class="flex items-center justify-between">
        <div>
          <h1 class="text-xl font-bold text-[#333]">团队成员</h1>
          <p class="text-gray-500 text-sm mt-1">管理项目团队成员 · {{ projectMembers.length }} 人</p>
        </div>
        <button @click="openNewMemberModal" class="btn-primary flex items-center gap-2">
          <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" /></svg>
          添加成员
        </button>
      </div>
    </header>

    <div class="grid grid-cols-2 gap-4">
      <div v-for="member in projectMembers" :key="member.id" class="card p-4 hover:shadow-md transition-shadow duration-200">
        <div class="flex items-start gap-4">
          <div class="w-11 h-11 rounded-full flex items-center justify-center text-white font-bold text-base flex-shrink-0" :style="{ backgroundColor: member.avatar_color }">
            {{ memberStore.getInitials(member.name) }}
          </div>
          <div class="flex-1 min-w-0">
            <div class="flex items-center gap-2">
              <h3 class="font-semibold text-[#333] truncate">{{ member.name }}</h3>
              <span class="badge" :class="getRoleBadgeClass(member.role)">{{ getRoleLabel(member.role) }}</span>
            </div>
            <p v-if="member.email" class="text-sm text-gray-400 mt-0.5 truncate">{{ member.email }}</p>
            <p class="text-xs text-gray-400 mt-1">{{ memberTaskCounts[member.id] || 0 }} 个任务</p>
          </div>
          <div class="flex items-center gap-1 flex-shrink-0">
            <button @click="openEditModal(member)" class="p-2 hover:bg-gray-100 rounded-lg transition-colors" title="编辑">
              <svg class="w-4 h-4 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" /></svg>
            </button>
            <button @click="deleteMember(member)" class="p-2 hover:bg-red-50 rounded-lg transition-colors" title="删除">
              <svg class="w-4 h-4 text-red-400" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" /></svg>
            </button>
          </div>
        </div>
      </div>
    </div>

    <div v-if="projectMembers.length === 0" class="text-center py-16">
      <div class="w-16 h-16 mx-auto bg-gray-100 rounded-full flex items-center justify-center">
        <svg class="w-8 h-8 text-gray-300" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4.354a4 4 0 110 5.292M15 21H3v-1a6 6 0 0112 0v1zm0 0h6v-1a6 6 0 00-9-5.197M13 7a4 4 0 11-8 0 4 4 0 018 0z" /></svg>
      </div>
      <p class="text-gray-500 mt-4">暂无成员</p>
      <p class="text-sm text-gray-400 mt-1">添加团队成员以开始协作</p>
      <button @click="openNewMemberModal" class="btn-primary mt-4">添加第一个成员</button>
    </div>

    <!-- Member Modal -->
    <Teleport to="body">
      <div v-if="showMemberModal" class="fixed inset-0 bg-black/40 flex items-center justify-center z-50 modal-backdrop" @click.self="showMemberModal = false">
        <div class="bg-white rounded-xl p-6 w-[480px] shadow-xl modal-content">
          <h2 class="text-lg font-bold text-[#333] mb-4">{{ editingMember ? '编辑成员' : '添加成员' }}</h2>
          <div class="space-y-4">
            <div><label class="block text-sm font-medium text-gray-700 mb-1">姓名</label><input v-model="formData.name" type="text" class="input-field" placeholder="输入成员姓名" @keyup.enter="saveMember" /></div>
            <div><label class="block text-sm font-medium text-gray-700 mb-1">邮箱</label><input v-model="formData.email" type="email" class="input-field" placeholder="输入邮箱（可选）" /></div>
            <div><label class="block text-sm font-medium text-gray-700 mb-1">角色</label><select v-model="formData.role" class="input-field"><option value="member">成员</option><option value="admin">管理员</option></select></div>
          </div>
          <div class="flex justify-end gap-3 mt-6">
            <button @click="showMemberModal = false" class="btn-secondary">取消</button>
            <button @click="saveMember" class="btn-primary">保存</button>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>
