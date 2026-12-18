export type StaffRole = 'staff' | 'manager' | 'admin';

export interface StaffUser {
  id: string;
  employee_id: string;
  email: string;
  name: string;
  role: StaffRole;
  expected_daily_minutes: number;
}

export interface StaffMember extends StaffUser {
  manager_id: string | null;
  is_active: boolean;
}

export interface Project {
  id: string;
  name: string;
  color: string;
  archived_at: string | null;
  created_at: string;
}

export interface Task {
  id: string;
  project_id: string;
  title: string;
  assignee_id: string | null;
  status: 'todo' | 'in_progress' | 'done';
  priority: 'low' | 'medium' | 'high';
  due_date: string | null;
  created_at: string;
  updated_at: string;
}

export interface SavedView {
  id: string;
  scope: string;
  name: string;
  query_state: Record<string, unknown>;
  created_at: string;
}

export interface TimesheetCell {
  project_id: string;
  project_name: string;
  project_color: string;
  work_date: string;
  total_minutes: number;
}

export interface TimeBlock {
  id: string;
  work_date: string;
  start_at: string;
  end_at: string;
  activity: string;
  project_id: string;
  task_id: string | null;
  tags: string[];
  edited_after_cutoff: boolean;
}

export interface TeamLog {
  id: string;
  staff_id: string;
  staff_name: string;
  work_date: string;
  start_at: string;
  end_at: string;
  activity: string;
  category_name: string;
  edited_after_cutoff: boolean;
}

export interface ProductivityResponse {
  active_staff_count: number;
  logged_minutes: number;
  expected_minutes: number;
  post_cutoff_edits: number;
  categories: { category_name: string; logged_minutes: number }[];
}

export interface AiInsightsResponse {
  trend: 'up' | 'down' | 'flat';
  trend_delta_percent: number;
  daily_metrics: { work_date: string; logged_minutes: number; post_cutoff_edits: number }[];
  advisory_insights: string[];
  human_review_required: boolean;
}

export interface StaffEvaluationsResponse {
  executive_summary: string;
  evaluations: {
    staff_id: string;
    name: string;
    email: string;
    logged_minutes: number;
    expected_minutes: number;
    utilization_percent: number;
    post_cutoff_edits: number;
    ai_summary: string;
  }[];
  human_review_required: boolean;
}

export interface ImportPreviewResponse {
  valid_count: number;
  errors: { row: number; field: string; message: string }[];
  payload_hash: string;
}

export interface SupportTicket {
  id: string;
  reporter_id: string;
  reporter_name: string;
  reporter_email: string;
  route: string;
  description: string;
  status: string;
  created_at: string;
  actions_json: unknown[];
  network_json: unknown[];
  console_json: unknown[];
  screenshots: string[];
}

async function requestJson<T>(url: string, init?: RequestInit): Promise<T> {
  const res = await fetch(url, {
    credentials: 'include',
    ...init,
    headers: {
      ...(init?.body instanceof FormData ? {} : { 'Content-Type': 'application/json' }),
      ...init?.headers,
    },
  });
  if (!res.ok) {
    const errBody = await res.json().catch(() => null);
    const msg = errBody?.error?.message || `Request failed (${res.status})`;
    throw new Error(msg);
  }
  if (res.status === 204) return undefined as T;
  return res.json() as Promise<T>;
}

export const api = {
  me: () => requestJson<{ staff: StaffUser }>('/api/auth/me'),
  logout: () => requestJson<void>('/api/auth/logout', { method: 'POST' }),
  listStaff: () => requestJson<StaffMember[]>('/api/admin/staff'),
  updateStaff: (
    id: string,
    body: { role?: StaffRole; is_active?: boolean; expected_daily_minutes?: number }
  ) =>
    requestJson<StaffMember>(`/api/admin/staff/${id}`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),
  listCategories: () => requestJson<Category[]>('/api/admin/categories'),
  listTimeBlocks: (from: string, to: string) =>
    requestJson<TimeBlock[]>(`/api/time-blocks?from=${from}&to=${to}`),
  createTimeBlock: (body: {
    start_at: string;
    end_at: string;
    activity: string;
    category_id: string;
  }) =>
    requestJson<TimeBlock>('/api/time-blocks', {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  deleteTimeBlock: (id: string) =>
    requestJson<void>(`/api/time-blocks/${id}`, { method: 'DELETE' }),
  teamLogs: (from: string, to: string) =>
    requestJson<TeamLog[]>(`/api/manager/team-logs?from=${from}&to=${to}`),
  productivity: (from: string, to: string) =>
    requestJson<ProductivityResponse>(`/api/admin/productivity?from=${from}&to=${to}`),
  aiInsights: (from: string, to: string) =>
    requestJson<AiInsightsResponse>(`/api/admin/ai-insights?from=${from}&to=${to}`),
  staffEvaluations: (from: string, to: string) =>
    requestJson<StaffEvaluationsResponse>(`/api/admin/staff-evaluations?from=${from}&to=${to}`),
  importPreview: (file: File) => {
    const fd = new FormData();
    fd.append('file', file);
    return requestJson<ImportPreviewResponse>('/api/admin/staff/import/preview', {
      method: 'POST',
      body: fd,
    });
  },
  importCommit: (file: File, payloadHash: string) => {
    const fd = new FormData();
    fd.append('file', file);
    fd.append('payload_hash', payloadHash);
    return requestJson<{ upserted_count: number }>('/api/admin/staff/import/commit', {
      method: 'POST',
      body: fd,
    });
  },
  listTickets: () => requestJson<SupportTicket[]>('/api/admin/tickets'),
  createTicket: (body: { route: string; description: string }) =>
    requestJson<SupportTicket>('/api/admin/tickets', {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  updateTicketStatus: (id: string, status: string) =>
    requestJson<SupportTicket>(`/api/admin/tickets/${id}`, {
      method: 'PATCH',
      body: JSON.stringify({ status }),
    }),
  listProjects: () => requestJson<Project[]>('/api/projects'),
  createProject: (body: { name: string; color?: string }) =>
    requestJson<Project>('/api/projects', {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  updateProject: (id: string, body: { name?: string; color?: string; archived?: boolean }) =>
    requestJson<Project>(`/api/projects/${id}`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),
  listTasks: () => requestJson<Task[]>('/api/tasks'),
  createTask: (body: {
    project_id: string;
    title: string;
    assignee_id?: string;
    status?: string;
    priority?: string;
    due_date?: string;
  }) =>
    requestJson<Task>('/api/tasks', {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  updateTask: (
    id: string,
    body: {
      project_id?: string;
      title?: string;
      assignee_id?: string;
      status?: string;
      priority?: string;
      due_date?: string;
    }
  ) =>
    requestJson<Task>(`/api/tasks/${id}`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),
  deleteTask: (id: string) =>
    requestJson<void>(`/api/tasks/${id}`, { method: 'DELETE' }),
  listSavedViews: (scope?: string) =>
    requestJson<SavedView[]>(`/api/saved-views${scope ? `?scope=${encodeURIComponent(scope)}` : ''}`),
  createSavedView: (body: { scope: string; name: string; query_state: Record<string, unknown> }) =>
    requestJson<SavedView>('/api/saved-views', {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  deleteSavedView: (id: string) =>
    requestJson<void>(`/api/saved-views/${id}`, { method: 'DELETE' }),
  getTimesheet: (from: string, to: string) =>
    requestJson<TimesheetCell[]>(`/api/timesheet?from=${from}&to=${to}`),
  copyLastWeek: (target_week_start: string) =>
    requestJson<{ copied_count: number }>('/api/timesheet/copy-last-week', {
      method: 'POST',
      body: JSON.stringify({ target_week_start }),
    }),
};
