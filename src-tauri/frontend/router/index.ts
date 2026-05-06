import { createRouter, createWebHashHistory } from 'vue-router'

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: '/',
      name: 'projects',
      component: () => import('../views/ProjectsView.vue')
    },
    {
      path: '/projects/:id',
      name: 'project-layout',
      component: () => import('../views/ProjectLayout.vue'),
      children: [
        {
          path: '',
          name: 'project-overview',
          component: () => import('../views/OverviewView.vue')
        },
        {
          path: 'kanban',
          name: 'kanban',
          component: () => import('../views/KanbanView.vue')
        },
        {
          path: 'members',
          name: 'members',
          component: () => import('../views/MembersView.vue')
        },
        {
          path: 'sprints',
          name: 'sprints',
          component: () => import('../views/SprintsView.vue')
        },
        {
          path: 'dashboard',
          name: 'dashboard',
          component: () => import('../views/DashboardView.vue')
        },
      ]
    },
    {
      path: '/settings',
      name: 'settings',
      component: () => import('../views/SettingsView.vue')
    }
  ]
})

export default router
