// Shared mock data & state for Alphabet Tracker HTML mockup
const STORAGE_KEY = 'alphabet_tracker_mock_v1';

// Fixed "today" in IST for consistent demo, or dynamic today
function getTodayIST() {
  return new Intl.DateTimeFormat('en-CA', {
    timeZone: 'Asia/Kolkata',
    year: 'numeric',
    month: '2-digit',
    day: '2-digit'
  }).format(new Date());
}

function shiftDate(dateStr, deltaDays) {
  const [y, m, d] = dateStr.split('-').map(Number);
  const dt = new Date(Date.UTC(y, m - 1, d + deltaDays));
  return dt.toISOString().slice(0, 10);
}

function buildInitialState() {
  const today = getTodayIST();
  const yesterday = shiftDate(today, -1);
  const twoDaysAgo = shiftDate(today, -2);

  return {
    currentUserEmail: 'ananya.rao@alphabet.school',
    categories: [
      { id: 'cat-1', name: 'Classroom Teaching', color: '#4f46e5', archived_at: null },
      { id: 'cat-2', name: 'Lesson Planning', color: '#059669', archived_at: null },
      { id: 'cat-3', name: 'Student Mentoring', color: '#d97706', archived_at: null },
      { id: 'cat-4', name: 'Admin & Meetings', color: '#64748b', archived_at: null },
      { id: 'cat-5', name: 'Exam Grading', color: '#db2777', archived_at: null }
    ],
    staff: [
      { id: 's-1', employee_id: 'EMP001', email: 'meera.iyer@alphabet.school', name: 'Meera Iyer', role: 'admin', manager_id: null, expected_daily_minutes: 480, is_active: true },
      { id: 's-2', employee_id: 'EMP002', email: 'rahul.menon@alphabet.school', name: 'Rahul Menon', role: 'manager', manager_id: 's-1', expected_daily_minutes: 480, is_active: true },
      { id: 's-3', employee_id: 'EMP003', email: 'ananya.rao@alphabet.school', name: 'Ananya Rao', role: 'staff', manager_id: 's-2', expected_daily_minutes: 480, is_active: true },
      { id: 's-4', employee_id: 'EMP004', email: 'karthik.nair@alphabet.school', name: 'Karthik Nair', role: 'staff', manager_id: 's-2', expected_daily_minutes: 480, is_active: true },
      { id: 's-5', employee_id: 'EMP005', email: 'priya.sharma@alphabet.school', name: 'Priya Sharma', role: 'manager', manager_id: 's-1', expected_daily_minutes: 480, is_active: true },
      { id: 's-6', employee_id: 'EMP006', email: 'dev.patel@alphabet.school', name: 'Dev Patel', role: 'staff', manager_id: 's-5', expected_daily_minutes: 420, is_active: true }
    ],
    time_blocks: [
      // Ananya (s-3) today
      { id: 'tb-1', staff_id: 's-3', work_date: today, start_time: '08:30', end_time: '10:30', activity: 'Grade 8 Mathematics — Algebra', category_id: 'cat-1', edited_after_cutoff: false, snapshot_manager_id: 's-2', updated_at: `${today}T10:32:00+05:30` },
      { id: 'tb-2', staff_id: 's-3', work_date: today, start_time: '11:00', end_time: '12:30', activity: 'Prepare Geometry worksheets', category_id: 'cat-2', edited_after_cutoff: false, snapshot_manager_id: 's-2', updated_at: `${today}T12:35:00+05:30` },
      { id: 'tb-3', staff_id: 's-3', work_date: today, start_time: '14:00', end_time: '15:30', activity: '1:1 Student remedial mentoring', category_id: 'cat-3', edited_after_cutoff: false, snapshot_manager_id: 's-2', updated_at: `${today}T15:31:00+05:30` },
      // Ananya yesterday (one edited after cutoff)
      { id: 'tb-4', staff_id: 's-3', work_date: yesterday, start_time: '09:00', end_time: '12:00', activity: 'Grade 7 & 8 Math sessions', category_id: 'cat-1', edited_after_cutoff: false, snapshot_manager_id: 's-2', updated_at: `${yesterday}T12:05:00+05:30` },
      { id: 'tb-5', staff_id: 's-3', work_date: yesterday, start_time: '13:30', end_time: '16:00', activity: 'Unit test paper grading (updated post-midnight)', category_id: 'cat-5', edited_after_cutoff: true, snapshot_manager_id: 's-2', updated_at: `${today}T00:42:00+05:30` },
      // Karthik (s-4)
      { id: 'tb-6', staff_id: 's-4', work_date: today, start_time: '09:00', end_time: '13:00', activity: 'Physics Lab & Grade 9 Mechanics', category_id: 'cat-1', edited_after_cutoff: false, snapshot_manager_id: 's-2', updated_at: `${today}T13:01:00+05:30` },
      { id: 'tb-7', staff_id: 's-4', work_date: yesterday, start_time: '10:00', end_time: '14:30', activity: 'Science Fair project reviews', category_id: 'cat-3', edited_after_cutoff: true, snapshot_manager_id: 's-2', updated_at: `${today}T01:15:00+05:30` },
      // Rahul (s-2)
      { id: 'tb-8', staff_id: 's-2', work_date: today, start_time: '09:30', end_time: '11:30', activity: 'STEM Dept weekly sync & curriculum', category_id: 'cat-4', edited_after_cutoff: false, snapshot_manager_id: 's-1', updated_at: `${today}T11:35:00+05:30` },
      // Dev (s-6)
      { id: 'tb-9', staff_id: 's-6', work_date: today, start_time: '08:45', end_time: '12:45', activity: 'English Literature & Essay Workshop', category_id: 'cat-1', edited_after_cutoff: false, snapshot_manager_id: 's-5', updated_at: `${today}T12:50:00+05:30` },
      { id: 'tb-10', staff_id: 's-6', work_date: twoDaysAgo, start_time: '14:00', end_time: '17:00', activity: 'Term essay rubric grading', category_id: 'cat-5', edited_after_cutoff: false, snapshot_manager_id: 's-5', updated_at: `${twoDaysAgo}T17:02:00+05:30` }
    ],
    audit_logs: [
      {
        id: 'aud-1',
        time_block_id: 'tb-5',
        actor_email: 'ananya.rao@alphabet.school',
        action: 'update',
        work_date: yesterday,
        cutoff_decision: 'LATE_EDIT (work_date < today_ist)',
        created_at: `${today}T00:42:00+05:30`,
        summary: 'Extended end_time 15:30 -> 16:00'
      },
      {
        id: 'aud-2',
        time_block_id: 'tb-7',
        actor_email: 'karthik.nair@alphabet.school',
        action: 'update',
        work_date: yesterday,
        cutoff_decision: 'LATE_EDIT (work_date < today_ist)',
        created_at: `${today}T01:15:00+05:30`,
        summary: 'Updated activity description'
      }
    ],
    support_tickets: [
      {
        id: 'tkt-1',
        reporter_email: 'meera.iyer@alphabet.school',
        route: '/admin/import',
        description: 'CSV preview hung when uploading 200-row roster with empty manager_employee_id.',
        status: 'open',
        created_at: `${today}T09:18:00+05:30`,
        actions_count: 6,
        screenshots: ['s3://alphabet-tickets/tkt-1/step-1.png', 's3://alphabet-tickets/tkt-1/step-2.png'],
        network: [
          { method: 'POST', url: '/api/admin/staff/import/preview', status: 422, request_id: 'req_9f2a1c', duration_ms: 142 }
        ]
      }
    ]
  };
}

function loadState() {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) return JSON.parse(raw);
  } catch (_) {}
  const init = buildInitialState();
  saveState(init);
  return init;
}

function saveState(state) {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
}

function resetState() {
  const init = buildInitialState();
  saveState(init);
  return init;
}

function timeToMinutes(t) {
  const [h, m] = t.split(':').map(Number);
  return h * 60 + m;
}

function formatMinutes(mins) {
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  return `${h}h ${String(m).padStart(2, '0')}m`;
}

function initials(name) {
  return name.split(' ').map(p => p[0]).join('').slice(0, 2).toUpperCase();
}

function renderSidebar(activeRoute) {
  const state = loadState();
  const user = state.staff.find(s => s.email === state.currentUserEmail) || state.staff[2];
  const links = [
    { href: 'calendar.html', label: 'My Calendar', key: 'calendar', group: 'Workspace' },
    { href: 'team.html', label: 'Team Logs', key: 'team', group: 'Manager' },
    { href: 'admin-dashboard.html', label: 'Org Dashboard', key: 'admin-dashboard', group: 'Admin' },
    { href: 'admin-import.html', label: 'Bulk Staff Import', key: 'admin-import', group: 'Admin' },
    { href: 'admin-tickets.html', label: 'Support Tickets', key: 'admin-tickets', group: 'Admin' }
  ];

  const groups = ['Workspace', 'Manager', 'Admin'];
  const navHtml = groups.map(g => {
    const items = links.filter(l => l.group === g).map(l => `
      <a class="nav-link ${activeRoute === l.key ? 'active' : ''}" href="${l.href}">
        <span>${l.label}</span>
      </a>
    `).join('');
    return `<div><div class="nav-group-label">${g}</div><div class="nav-list">${items}</div></div>`;
  }).join('');

  return `
    <aside class="sidebar">
      <a class="brand" href="calendar.html">
        <span class="brand-mark">A</span>
        <span>Alphabet Tracker</span>
      </a>
      ${navHtml}
      <div class="sidebar-footer">
        <div class="user-chip">
          <div class="avatar">${initials(user.name)}</div>
          <div class="user-meta">
            <div class="user-name">${user.name}</div>
            <div class="user-role">${user.role.toUpperCase()} • IST</div>
          </div>
        </div>
        <div style="display:flex; gap:6px;">
          <a href="login.html" class="btn btn-sm" style="flex:1;">Switch User</a>
          <button type="button" class="btn btn-sm" onclick="resetState(); location.reload();" title="Reset demo data">Reset</button>
        </div>
      </div>
    </aside>
  `;
}
