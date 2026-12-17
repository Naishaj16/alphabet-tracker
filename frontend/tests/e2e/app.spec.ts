import { test, expect } from '@playwright/test';

test('admin can navigate calendar, team, dashboard (with Phase 2 AI insights), import, and tickets', async ({
  page,
}) => {
  await page.route('**/api/auth/me', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({
        staff: {
          id: 'u1',
          employee_id: 'EMP-001',
          email: 'admin@alphabet.school',
          name: 'Dr. Rao',
          role: 'admin',
          expected_daily_minutes: 480,
        },
      }),
    })
  );

  await page.route('**/api/admin/categories', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify([{ id: 'c1', name: 'Teaching', archived_at: null }]),
    })
  );

  await page.route('**/api/time-blocks*', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify([
        {
          id: 'b1',
          work_date: '2026-12-17',
          start_at: '2026-12-17T09:00:00+05:30',
          end_at: '2026-12-17T10:00:00+05:30',
          activity: 'Grade 5 Math',
          category_id: 'c1',
          edited_after_cutoff: true,
        },
      ]),
    })
  );

  await page.route('**/api/manager/team-logs*', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify([
        {
          id: 't1',
          staff_id: 'u2',
          staff_name: 'Anita Sharma',
          work_date: '2026-12-17',
          start_at: '2026-12-17T09:00:00+05:30',
          end_at: '2026-12-17T10:00:00+05:30',
          activity: 'Science Lab',
          category_name: 'Teaching',
          edited_after_cutoff: false,
        },
      ]),
    })
  );

  await page.route('**/api/admin/productivity*', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({
        active_staff_count: 24,
        logged_minutes: 9600,
        expected_minutes: 11520,
        post_cutoff_edits: 2,
        categories: [{ category_name: 'Teaching', logged_minutes: 6000 }],
      }),
    })
  );

  await page.route('**/api/admin/ai-insights*', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({
        trend: 'up',
        trend_delta_percent: 12.5,
        daily_metrics: [],
        advisory_insights: ['Logged hours trended up by 12.5% in the second half.'],
        human_review_required: true,
      }),
    })
  );

  await page.route('**/api/admin/staff', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify([
        {
          id: 'u2',
          employee_id: 'STF-001',
          email: 'staff@alphabet.school',
          name: 'Anita Sharma',
          role: 'staff',
          manager_id: null,
          expected_daily_minutes: 480,
          is_active: true,
        },
      ]),
    })
  );

  await page.route('**/api/admin/tickets', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify([
        {
          id: 'tk1',
          reporter_id: 'u1',
          route: 'calendar',
          description: 'Sample bug report',
          status: 'open',
          created_at: '2026-12-17T10:00:00Z',
          actions_json: [],
          network_json: [],
          console_json: [],
          screenshots: [],
        },
      ]),
    })
  );

  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Time Calendar' })).toBeVisible();
  await expect(page.getByText('Edited after cutoff')).toBeVisible();

  await page.getByRole('button', { name: 'Team Logs' }).click();
  await expect(page.getByText('Anita Sharma')).toBeVisible();

  await page.getByRole('button', { name: 'Dashboard' }).click();
  await expect(page.getByText('Productivity Trend: UP (12.5%)')).toBeVisible();

  await page.getByRole('button', { name: 'Manage Staff' }).click();
  await expect(page.getByRole('heading', { name: 'Manage Staff' })).toBeVisible();
  await expect(page.getByText('staff@alphabet.school')).toBeVisible();

  await page.getByRole('button', { name: 'Import Staff' }).click();
  await expect(page.getByRole('heading', { name: 'Import Staff CSV' })).toBeVisible();

  await page.getByRole('button', { name: 'Bug Tickets' }).click();
  await expect(page.getByRole('button', { name: 'Copy Debug Bundle' })).toBeVisible();
});
