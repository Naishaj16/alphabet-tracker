import { useEffect, useMemo, useState } from 'react';
import {
  api,
  type AiInsightsResponse,
  type ProductivityResponse,
  type Project,
  type SavedView,
  type StaffMember,
  type StaffUser,
  type SupportTicket,
  type Task,
  type TeamLog,
  type TimeBlock,
  type TimesheetCell,
} from './api';
import { EmptyState } from './components/EmptyState';
import { Toolbar } from './components/Toolbar';
import { WeekCalendarGrid } from './components/WeekCalendarGrid';
import { WidgetErrorBoundary } from './components/WidgetErrorBoundary';

type Route = 'calendar' | 'reports' | 'projects' | 'tasks' | 'team' | 'staff' | 'tickets';
type CalendarView = 'week' | 'split' | 'list' | 'timesheet';
type TasksView = 'list' | 'board';

function getWeekDays(anchorDate: string): string[] {
  const d = new Date(anchorDate + 'T00:00:00');
  const day = d.getDay();
  const diffToMon = (day === 0 ? -6 : 1 - day);
  const mon = new Date(d);
  mon.setDate(d.getDate() + diffToMon);
  return Array.from({ length: 7 }, (_, i) => {
    const cur = new Date(mon);
    cur.setDate(mon.getDate() + i);
    return cur.toISOString().slice(0, 10);
  });
}

function shiftDate(dateStr: string, days: number): string {
  const d = new Date(dateStr + 'T00:00:00');
  d.setDate(d.getDate() + days);
  return d.toISOString().slice(0, 10);
}

export default function App() {
  const [user, setUser] = useState<StaffUser | null>(null);
  const [loading, setLoading] = useState(true);
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);

  // URL-synced state
  const params = new URLSearchParams(window.location.search);
  const [route, setRoute] = useState<Route>((params.get('route') as Route) || 'calendar');
  const [calView, setCalView] = useState<CalendarView>(
    (params.get('cv') as CalendarView) || (localStorage.getItem('calView') as CalendarView) || 'week'
  );
  const [tasksView, setTasksView] = useState<TasksView>((params.get('tv') as TasksView) || 'list');
  const [groupBy, setGroupBy] = useState(params.get('gb') || 'date');
  const [sortBy, setSortBy] = useState(params.get('s') || 'start_at');

  const today = new Date().toISOString().slice(0, 10);
  const [date, setDate] = useState(params.get('d') || today);
  const [error, setError] = useState<string | null>(null);

  // Data state
  const [projects, setProjects] = useState<Project[]>([]);
  const [tasks, setTasks] = useState<Task[]>([]);
  const [blocks, setBlocks] = useState<TimeBlock[]>([]);
  const [timesheet, setTimesheet] = useState<TimesheetCell[]>([]);
  const [savedViews, setSavedViews] = useState<SavedView[]>([]);
  const [teamLogs, setTeamLogs] = useState<TeamLog[]>([]);
  const [productivity, setProductivity] = useState<ProductivityResponse | null>(null);
  const [aiInsights, setAiInsights] = useState<AiInsightsResponse | null>(null);
  const [staffList, setStaffList] = useState<StaffMember[]>([]);
  const [tickets, setTickets] = useState<SupportTicket[]>([]);

  // Global Quick-Log Bar state (manual only)
  const [activity, setActivity] = useState('');
  const [projectId, setProjectId] = useState('');
  const [taskId, setTaskId] = useState('');
  const [tagsInput, setTagsInput] = useState('');
  const [startHour, setStartHour] = useState('09:00');
  const [endHour, setEndHour] = useState('10:00');

  // New Project / Task forms
  const [newProjName, setNewProjName] = useState('');
  const [newProjColor, setNewProjColor] = useState('#b8338a');
  const [newTaskTitle, setNewTaskTitle] = useState('');
  const [taskDrawerOpen, setTaskDrawerOpen] = useState(false);
  const [taskPriority, setTaskPriority] = useState<'low' | 'medium' | 'high'>('medium');
  const [taskStatus, setTaskStatus] = useState<'todo' | 'in_progress' | 'done'>('todo');
  const [taskDueDate, setTaskDueDate] = useState('');
  const [newTicketDesc, setNewTicketDesc] = useState('');

  const weekDays = useMemo(() => getWeekDays(date), [date]);
  const weekFrom = weekDays[0];
  const weekTo = weekDays[6];

  // Sync state to URL
  useEffect(() => {
    const next = new URLSearchParams();
    next.set('route', route);
    next.set('cv', calView);
    next.set('tv', tasksView);
    next.set('gb', groupBy);
    next.set('s', sortBy);
    next.set('d', date);
    window.history.replaceState(null, '', `?${next.toString()}`);
    localStorage.setItem('calView', calView);
  }, [route, calView, tasksView, groupBy, sortBy, date]);

  useEffect(() => {
    api
      .me()
      .then((res) => setUser(res.staff))
      .catch(() => setUser(null))
      .finally(() => setLoading(false));
  }, []);

  useEffect(() => {
    if (!user) return;
    api.listProjects().then((ps) => {
      setProjects(ps);
      if (ps.length > 0 && !projectId) setProjectId(ps[0].id);
    }).catch(() => {});
    api.listTasks().then(setTasks).catch(() => {});
    api.listSavedViews(route).then(setSavedViews).catch(() => {});
  }, [user, route, projectId]);

  useEffect(() => {
    if (!user) return;
    setError(null);
    if (route === 'calendar') {
      api.listTimeBlocks(weekFrom, weekTo).then(setBlocks).catch((e: Error) => setError(e.message));
      if (calView === 'timesheet') {
        api.getTimesheet(weekFrom, weekTo).then(setTimesheet).catch((e: Error) => setError(e.message));
      }
    } else if (route === 'team') {
      api.teamLogs(date, date).then(setTeamLogs).catch((e: Error) => setError(e.message));
    } else if (route === 'reports') {
      api.productivity(weekFrom, weekTo).then(setProductivity).catch((e: Error) => setError(e.message));
      api.aiInsights(weekFrom, weekTo).then(setAiInsights).catch(() => {});
    } else if (route === 'staff') {
      api.listStaff().then(setStaffList).catch((e: Error) => setError(e.message));
    } else if (route === 'tickets') {
      api.listTickets().then(setTickets).catch((e: Error) => setError(e.message));
    }
  }, [user, route, calView, date, weekFrom, weekTo]);

  async function handleQuickLog(e: React.FormEvent) {
    e.preventDefault();
    if (!projectId || !activity.trim()) return;
    setError(null);
    try {
      const start_at = new Date(`${date}T${startHour}:00`).toISOString();
      const end_at = new Date(`${date}T${endHour}:00`).toISOString();
      const tags = tagsInput
        .split(',')
        .map((t) => t.trim())
        .filter(Boolean);
      await api.createTimeBlock({
        start_at,
        end_at,
        activity: activity.trim(),
        project_id: projectId,
        task_id: taskId || undefined,
        tags,
      } as Parameters<typeof api.createTimeBlock>[0]);
      setActivity('');
      setTagsInput('');
      const updated = await api.listTimeBlocks(weekFrom, weekTo);
      setBlocks(updated);
    } catch (err) {
      setError((err as Error).message);
    }
  }

  async function handleSaveView() {
    const name = window.prompt('Name this view:');
    if (!name) return;
    await api.createSavedView({
      scope: route,
      name,
      query_state: { calView, tasksView, groupBy, sortBy, date },
    });
    const views = await api.listSavedViews(route);
    setSavedViews(views);
  }

  async function handleCreateProject(e: React.FormEvent) {
    e.preventDefault();
    if (!newProjName.trim()) return;
    await api.createProject({ name: newProjName.trim(), color: newProjColor });
    setNewProjName('');
    setProjects(await api.listProjects());
  }

  async function handleCreateTask(e: React.FormEvent) {
    e.preventDefault();
    if (!newTaskTitle.trim() || !projectId) return;
    await api.createTask({
      project_id: projectId,
      title: newTaskTitle.trim(),
      priority: taskPriority,
      status: taskStatus,
      due_date: taskDueDate || undefined,
    });
    setNewTaskTitle('');
    setTaskDueDate('');
    setTaskDrawerOpen(false);
    setTasks(await api.listTasks());
  }

  if (loading) return <div className="page-content">Loading...</div>;
  if (!user) {
    return (
      <div className="empty-state" style={{ maxWidth: 420, margin: '80px auto' }}>
        <h3>Alphabet Tracker</h3>
        <p>Sign in to log your time and manage projects.</p>
        <a className="btn-primary" href="/api/auth/google" style={{ textDecoration: 'none', display: 'inline-block' }}>
          Sign in with Google
        </a>
        <div style={{ marginTop: 16, display: 'flex', gap: 8, justifyContent: 'center', flexWrap: 'wrap' }}>
          <a className="btn-secondary" href="/api/auth/dev-login?email=staff@alphabet.local" style={{ textDecoration: 'none' }}>
            Dev: Staff
          </a>
          <a className="btn-secondary" href="/api/auth/dev-login?email=manager@alphabet.local" style={{ textDecoration: 'none' }}>
            Dev: Manager
          </a>
          <a className="btn-secondary" href="/api/auth/dev-login?email=admin@alphabet.local" style={{ textDecoration: 'none' }}>
            Dev: Admin
          </a>
        </div>
      </div>
    );
  }

  const projectMap = new Map(projects.map((p) => [p.id, p]));

  return (
    <div className="app-shell">
      {/* Collapsible Left Sidebar */}
      <aside className={`sidebar ${sidebarCollapsed ? 'collapsed' : ''}`}>
        <div className="sidebar-header">
          <span className="brand-title">Alphabet</span>
          <button
            className="icon-btn"
            onClick={() => setSidebarCollapsed(!sidebarCollapsed)}
            title="Toggle sidebar"
          >
            ☰
          </button>
        </div>

        <div className="nav-group">
          <div className="nav-group-label">Track</div>
          <button className={`nav-item ${route === 'calendar' ? 'active' : ''}`} onClick={() => setRoute('calendar')}>
            <span>◷</span><span className="nav-label">Calendar</span>
          </button>
        </div>

        {(user.role === 'admin' || user.role === 'manager') && (
          <div className="nav-group">
            <div className="nav-group-label">Analyze</div>
            {user.role === 'admin' && (
              <button className={`nav-item ${route === 'reports' ? 'active' : ''}`} onClick={() => setRoute('reports')}>
                <span>◔</span><span className="nav-label">Reports</span>
              </button>
            )}
            <button className={`nav-item ${route === 'team' ? 'active' : ''}`} onClick={() => setRoute('team')}>
              <span>☷</span><span className="nav-label">Team Logs</span>
            </button>
          </div>
        )}

        <div className="nav-group">
          <div className="nav-group-label">Manage</div>
          <button className={`nav-item ${route === 'projects' ? 'active' : ''}`} onClick={() => setRoute('projects')}>
            <span>▣</span><span className="nav-label">Projects</span>
          </button>
          {(user.role === 'admin' || user.role === 'manager') && (
            <button className={`nav-item ${route === 'staff' ? 'active' : ''}`} onClick={() => setRoute('staff')}>
              <span>♟</span><span className="nav-label">Staff</span>
            </button>
          )}
          <button className={`nav-item ${route === 'tickets' ? 'active' : ''}`} onClick={() => setRoute('tickets')}>
            <span>⚑</span><span className="nav-label">Tickets</span>
          </button>
        </div>

        <div className="sidebar-footer">
          <div className="user-meta" style={{ fontSize: 12 }}>
            <strong>{user.name}</strong>
            <div style={{ color: 'var(--text-muted)' }}>{user.role}</div>
          </div>
          <button className="btn-secondary" style={{ padding: '4px 8px', fontSize: 11 }} onClick={() => api.logout().then(() => setUser(null))}>
            Out
          </button>
        </div>
      </aside>

      {/* Main Content */}
      <div className="main-area">
        {/* Global Quick-Log Bar (Manual Only) */}
        <form className="quick-log-bar" onSubmit={handleQuickLog}>
          <input
            className="quick-log-input"
            placeholder="What did you work on?"
            value={activity}
            onChange={(e) => setActivity(e.target.value)}
          />
          <select className="quick-log-select" value={projectId} onChange={(e) => setProjectId(e.target.value)}>
            {projects.filter((p) => !p.archived_at).map((p) => (
              <option key={p.id} value={p.id}>{p.name}</option>
            ))}
          </select>
          <input
            className="quick-log-select"
            style={{ width: 120 }}
            placeholder="#tags (comma)"
            value={tagsInput}
            onChange={(e) => setTagsInput(e.target.value)}
          />
          <input className="quick-log-time" type="time" value={startHour} onChange={(e) => setStartHour(e.target.value)} />
          <span>–</span>
          <input className="quick-log-time" type="time" value={endHour} onChange={(e) => setEndHour(e.target.value)} />
          <button className="btn-primary" type="submit">+ Log</button>
        </form>

        <main className="page-content">
          {error && <div className="widget-error" style={{ marginBottom: 14 }}>{error}</div>}

          {/* CALENDAR ROUTE */}
          {route === 'calendar' && (
            <>
              <div className="page-header">
                <h1 className="page-title">Calendar · {calView.charAt(0).toUpperCase() + calView.slice(1)}</h1>
              </div>
              <Toolbar
                savedViews={savedViews}
                onSaveView={handleSaveView}
                onSelectView={(v) => {
                  const qs = v.query_state as Record<string, string>;
                  if (qs.calView) setCalView(qs.calView as CalendarView);
                  if (qs.groupBy) setGroupBy(qs.groupBy);
                  if (qs.date) setDate(qs.date);
                }}
                groupBy={groupBy}
                groupByOptions={[
                  { value: 'date', label: 'Date' },
                  { value: 'project', label: 'Project' },
                ]}
                onGroupByChange={setGroupBy}
                dateLabel={`${weekFrom} – ${weekTo}`}
                onPrevDate={() => setDate(shiftDate(date, -7))}
                onNextDate={() => setDate(shiftDate(date, 7))}
                views={[
                  { value: 'week', label: 'Week' },
                  { value: 'split', label: 'Split' },
                  { value: 'list', label: 'List' },
                  { value: 'timesheet', label: 'Timesheet' },
                ]}
                activeView={calView}
                onViewChange={(v) => setCalView(v as CalendarView)}
              />

              {calView === 'week' && (
                <WeekCalendarGrid
                  weekDays={weekDays}
                  blocks={blocks}
                  projectMap={projectMap}
                  onCreateRange={(d, s, e) => {
                    setDate(d);
                    setStartHour(s);
                    setEndHour(e);
                    const desc = window.prompt(`Log time (${d} ${s}–${e}): What did you work on?`);
                    if (desc && desc.trim() && projectId) {
                      const start_at = new Date(`${d}T${s}:00`).toISOString();
                      const end_at = new Date(`${d}T${e}:00`).toISOString();
                      api.createTimeBlock({
                        start_at,
                        end_at,
                        activity: desc.trim(),
                        project_id: projectId,
                      } as Parameters<typeof api.createTimeBlock>[0])
                        .then(() => api.listTimeBlocks(weekFrom, weekTo).then(setBlocks))
                        .catch((err: Error) => setError(err.message));
                    }
                  }}
                />
              )}

              {calView === 'list' && (
                blocks.length === 0 ? (
                  <EmptyState
                    title="No time logged this week"
                    description="Use the Quick-Log bar above to add your first time block."
                  />
                ) : (
                  <table className="data-table">
                    <thead>
                      <tr>
                        <th>Date</th>
                        <th>Time</th>
                        <th>Activity</th>
                        <th>Project</th>
                        <th>Tags</th>
                      </tr>
                    </thead>
                    <tbody>
                      {blocks.map((b) => (
                        <tr key={b.id}>
                          <td>{b.work_date}</td>
                          <td>{b.start_at.slice(11, 16)} – {b.end_at.slice(11, 16)}</td>
                          <td>{b.activity}</td>
                          <td>{projectMap.get(b.project_id)?.name || '—'}</td>
                          <td>{b.tags?.map((t) => <span key={t} className="tag-pill">#{t}</span>)}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )
              )}

              {calView === 'split' && (
                <div className="split-layout">
                  <div className="week-grid" style={{ gridTemplateColumns: 'repeat(3, 1fr)' }}>
                    {weekDays.slice(0, 3).map((day) => (
                      <div key={day} className="week-col">
                        <div className="week-col-header">{day}</div>
                        {blocks.filter((b) => b.work_date === day).map((b) => (
                          <div key={b.id} className="time-chip">
                            <strong>{b.activity}</strong>
                          </div>
                        ))}
                      </div>
                    ))}
                  </div>
                  <table className="data-table">
                    <thead><tr><th>Date</th><th>Activity</th><th>Time</th></tr></thead>
                    <tbody>
                      {blocks.map((b) => (
                        <tr key={b.id}>
                          <td>{b.work_date}</td>
                          <td>{b.activity}</td>
                          <td>{b.start_at.slice(11, 16)}–{b.end_at.slice(11, 16)}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}

              {calView === 'timesheet' && (
                <div className="card">
                  <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: 12 }}>
                    <strong>Weekly Timesheet</strong>
                    <button
                      className="btn-secondary"
                      onClick={async () => {
                        await api.copyLastWeek(weekFrom);
                        setTimesheet(await api.getTimesheet(weekFrom, weekTo));
                      }}
                    >
                      Copy last week
                    </button>
                  </div>
                  {timesheet.length === 0 ? (
                    <EmptyState
                      title="No timesheet entries this week"
                      description="Log time above or copy last week's entries."
                    />
                  ) : (
                    <table className="data-table">
                      <thead>
                        <tr>
                          <th>Project</th>
                          {weekDays.map((d) => <th key={d}>{d.slice(5)}</th>)}
                        </tr>
                      </thead>
                      <tbody>
                        {Array.from(new Set(timesheet.map((c) => c.project_id))).map((pid) => {
                          const pName = timesheet.find((c) => c.project_id === pid)?.project_name || '';
                          return (
                            <tr key={pid}>
                              <td><strong>{pName}</strong></td>
                              {weekDays.map((d) => {
                                const cell = timesheet.find((c) => c.project_id === pid && c.work_date === d);
                                return <td key={d}>{cell ? `${(cell.total_minutes / 60).toFixed(1)}h` : '—'}</td>;
                              })}
                            </tr>
                          );
                        })}
                      </tbody>
                    </table>
                  )}
                </div>
              )}
            </>
          )}

          {/* PROJECTS ROUTE */}
          {route === 'projects' && (
            <>
              <div className="page-header">
                <h1 className="page-title">Projects</h1>
              </div>
              {user.role === 'admin' && (
                <form className="card" style={{ display: 'flex', gap: 10 }} onSubmit={handleCreateProject}>
                  <input
                    className="quick-log-input"
                    placeholder="New project name..."
                    value={newProjName}
                    onChange={(e) => setNewProjName(e.target.value)}
                  />
                  <input type="color" value={newProjColor} onChange={(e) => setNewProjColor(e.target.value)} />
                  <button className="btn-primary" type="submit">+ New Project</button>
                </form>
              )}
              {projects.length === 0 ? (
                <EmptyState title="No projects yet" description="Ask an admin to create projects." />
              ) : (
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Project</th>
                      <th>Status</th>
                      {user.role === 'admin' && <th>Action</th>}
                    </tr>
                  </thead>
                  <tbody>
                    {projects.map((p) => (
                      <tr key={p.id}>
                        <td><span className="badge-dot" style={{ background: p.color }} />{p.name}</td>
                        <td>{p.archived_at ? 'Archived' : 'Active'}</td>
                        {user.role === 'admin' && (
                          <td>
                            <button
                              className="btn-secondary"
                              onClick={async () => {
                                await api.updateProject(p.id, { archived: !p.archived_at });
                                setProjects(await api.listProjects());
                              }}
                            >
                              {p.archived_at ? 'Restore' : 'Archive'}
                            </button>
                          </td>
                        )}
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </>
          )}

          {/* TASKS ROUTE */}
          {route === 'tasks' && (
            <>
              <div className="page-header">
                <h1 className="page-title">Tasks · {tasksView === 'list' ? 'List' : 'Board'}</h1>
              </div>
              <Toolbar
                views={[
                  { value: 'list', label: 'List' },
                  { value: 'board', label: 'Board' },
                ]}
                activeView={tasksView}
                onViewChange={(v) => setTasksView(v as TasksView)}
                rightSlot={
                  <button className="btn-primary" type="button" onClick={() => setTaskDrawerOpen(true)}>
                    + New task
                  </button>
                }
              />
              {tasks.length === 0 ? (
                <EmptyState title="What do you plan to work on today?" description="Create your first task to organize your time." />
              ) : tasksView === 'list' ? (
                <table className="data-table">
                  <thead><tr><th>Task</th><th>Project</th><th>Status</th><th>Priority</th></tr></thead>
                  <tbody>
                    {tasks.map((t) => (
                      <tr key={t.id}>
                        <td>{t.title}</td>
                        <td>{projectMap.get(t.project_id)?.name || '—'}</td>
                        <td>
                          <select
                            className="quick-log-select"
                            value={t.status}
                            onChange={async (e) => {
                              await api.updateTask(t.id, { status: e.target.value });
                              setTasks(await api.listTasks());
                            }}
                          >
                            <option value="todo">To Do</option>
                            <option value="in_progress">In Progress</option>
                            <option value="done">Done</option>
                          </select>
                        </td>
                        <td>{t.priority}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              ) : (
                <div className="kanban-board">
                  {(['todo', 'in_progress', 'done'] as const).map((col) => (
                    <div
                      key={col}
                      className="kanban-col"
                      onDragOver={(e) => e.preventDefault()}
                      onDrop={async (e) => {
                        const tid = e.dataTransfer.getData('text/plain');
                        if (!tid) return;
                        await api.updateTask(tid, { status: col });
                        setTasks(await api.listTasks());
                      }}
                    >
                      <h4>{col.replace('_', ' ')} ({tasks.filter((t) => t.status === col).length})</h4>
                      {tasks.filter((t) => t.status === col).map((t) => (
                        <div
                          key={t.id}
                          className="task-card"
                          draggable
                          onDragStart={(e) => e.dataTransfer.setData('text/plain', t.id)}
                          style={{ cursor: 'grab' }}
                        >
                          <strong>{t.title}</strong>
                          <div style={{ fontSize: 11, color: 'var(--text-muted)', marginTop: 4 }}>
                            {projectMap.get(t.project_id)?.name || 'Project'} · {t.priority}
                          </div>
                        </div>
                      ))}
                    </div>
                  ))}
                </div>
              )}
            </>
          )}

          {/* REPORTS ROUTE */}
          {route === 'reports' && (
            <>
              <div className="page-header">
                <h1 className="page-title">Reports</h1>
              </div>
              <WidgetErrorBoundary title="Productivity Summary">
                {productivity ? (
                  <div className="card">
                    <h3>Summary ({weekFrom} – {weekTo})</h3>
                    <p style={{ marginTop: 6, fontSize: 13 }}>
                      Logged: <strong>{(productivity.logged_minutes / 60).toFixed(1)}h</strong> / Expected:{' '}
                      <strong>{(productivity.expected_minutes / 60).toFixed(1)}h</strong> · Staff:{' '}
                      <strong>{productivity.active_staff_count}</strong>
                    </p>
                  </div>
                ) : (
                  <EmptyState title="No report data yet" description="Log time to see your productivity summary." />
                )}
              </WidgetErrorBoundary>
              {aiInsights && (
                <WidgetErrorBoundary title="AI Insights">
                  <div className="card">
                    <h3>Insights ({aiInsights.trend})</h3>
                    <ul style={{ paddingLeft: 18, marginTop: 8, fontSize: 13 }}>
                      {aiInsights.advisory_insights.map((ins, idx) => <li key={idx}>{ins}</li>)}
                    </ul>
                  </div>
                </WidgetErrorBoundary>
              )}
            </>
          )}

          {/* TEAM, STAFF, TICKETS */}
          {route === 'team' && (
            <div className="card">
              <h2 style={{ marginBottom: 12 }}>Team Logs ({date})</h2>
              {teamLogs.length === 0 ? (
                <EmptyState title="No team logs" description="No entries found for this date." />
              ) : (
                <table className="data-table">
                  <thead><tr><th>Staff</th><th>Activity</th><th>Project</th></tr></thead>
                  <tbody>
                    {teamLogs.map((l) => (
                      <tr key={l.id}><td>{l.staff_name}</td><td>{l.activity}</td><td>{l.category_name}</td></tr>
                    ))}
                  </tbody>
                </table>
              )}
            </div>
          )}

          {route === 'staff' && (
            <div className="card">
              <h2 style={{ marginBottom: 12 }}>Staff</h2>
              <table className="data-table">
                <thead><tr><th>Name</th><th>Email</th><th>Role</th></tr></thead>
                <tbody>
                  {staffList.map((s) => (
                    <tr key={s.id}><td>{s.name}</td><td>{s.email}</td><td>{s.role}</td></tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}

          {route === 'tickets' && (
            <div className="card">
              <h2 style={{ marginBottom: 12 }}>Support Tickets</h2>
              <form
                style={{ display: 'flex', gap: 10, marginBottom: 16 }}
                onSubmit={async (e) => {
                  e.preventDefault();
                  if (!newTicketDesc.trim()) return;
                  await api.createTicket({ route, description: newTicketDesc.trim() });
                  setNewTicketDesc('');
                  setTickets(await api.listTickets());
                }}
              >
                <input
                  className="quick-log-input"
                  placeholder="Describe your issue or request..."
                  value={newTicketDesc}
                  onChange={(e) => setNewTicketDesc(e.target.value)}
                />
                <button className="btn-primary" type="submit">+ New Ticket</button>
              </form>
              {tickets.length === 0 ? (
                <EmptyState title="No tickets" description="All clear!" />
              ) : (
                <table className="data-table">
                  <thead><tr><th>Route</th><th>Description</th><th>Status</th></tr></thead>
                  <tbody>
                    {tickets.map((t) => (
                      <tr key={t.id}><td>{t.route}</td><td>{t.description}</td><td>{t.status}</td></tr>
                    ))}
                  </tbody>
                </table>
              )}
            </div>
          )}
        </main>
      </div>

      {/* Toggl-style New Task Slide-Over Drawer */}
      {taskDrawerOpen && (
        <div className="drawer-backdrop" onClick={() => setTaskDrawerOpen(false)}>
          <form className="drawer-panel" onClick={(e) => e.stopPropagation()} onSubmit={handleCreateTask}>
            <div className="drawer-header">
              <span>New task</span>
              <button type="button" className="icon-btn" onClick={() => setTaskDrawerOpen(false)}>✕</button>
            </div>
            <div className="drawer-body">
              <input
                className="drawer-title-input"
                placeholder="Task name"
                autoFocus
                value={newTaskTitle}
                onChange={(e) => setNewTaskTitle(e.target.value)}
              />
              <div className="drawer-row">
                <span className="drawer-row-label">Project</span>
                <select className="quick-log-select" value={projectId} onChange={(e) => setProjectId(e.target.value)}>
                  {projects.filter((p) => !p.archived_at).map((p) => (
                    <option key={p.id} value={p.id}>{p.name}</option>
                  ))}
                </select>
              </div>
              <div className="drawer-row">
                <span className="drawer-row-label">Due date</span>
                <input className="quick-log-select" type="date" value={taskDueDate} onChange={(e) => setTaskDueDate(e.target.value)} />
              </div>
              <div className="drawer-row">
                <span className="drawer-row-label">Priority</span>
                <select className="quick-log-select" value={taskPriority} onChange={(e) => setTaskPriority(e.target.value as 'low' | 'medium' | 'high')}>
                  <option value="low">Low</option>
                  <option value="medium">Medium</option>
                  <option value="high">High</option>
                </select>
              </div>
              <div className="drawer-row">
                <span className="drawer-row-label">Status</span>
                <select className="quick-log-select" value={taskStatus} onChange={(e) => setTaskStatus(e.target.value as 'todo' | 'in_progress' | 'done')}>
                  <option value="todo">Todo</option>
                  <option value="in_progress">In Progress</option>
                  <option value="done">Done</option>
                </select>
              </div>
            </div>
            <div className="drawer-footer">
              <button type="button" className="btn-secondary" onClick={() => setTaskDrawerOpen(false)}>Cancel</button>
              <button type="submit" className="btn-primary">Create task</button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
}
