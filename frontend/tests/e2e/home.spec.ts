import { expect, test } from "@playwright/test";

const apiUrl = "http://localhost:8080";

test.beforeEach(async ({ page }) => {
  await page.route(`${apiUrl}/health`, async (route) => {
    await route.fulfill({
      contentType: "application/json",
      json: {
        service: "rust-next-data-backend",
        postgres_version: "PostgreSQL 18 on aarch64-unknown-linux-musl",
        clickhouse_version: "25.12.1.1",
      },
    });
  });

  await page.route(`${apiUrl}/api/summary`, async (route) => {
    await route.fulfill({
      contentType: "application/json",
      json: {
        postgres_events: 3,
        clickhouse_events: 3,
      },
    });
  });
});

test("renders stack status from backend APIs", async ({ page }) => {
  await page.goto("/");

  await expect(
    page.getByRole("heading", { name: "Stack prep workbench" }),
  ).toBeVisible();
  await expect(page.getByText("rust-next-data-backend")).toBeVisible();
  await expect(page.getByText("3").first()).toBeVisible();
  await expect(page.getByText("PostgreSQL 18")).toBeVisible();
  await expect(page.getByText("25.12.1.1")).toBeVisible();
});

test("submits an event and refreshes the summary", async ({ page }) => {
  let summaryRequests = 0;

  await page.route(`${apiUrl}/api/summary`, async (route) => {
    summaryRequests += 1;
    await route.fulfill({
      contentType: "application/json",
      json: {
        postgres_events: summaryRequests === 1 ? 3 : 4,
        clickhouse_events: summaryRequests === 1 ? 3 : 4,
      },
    });
  });

  await page.route(`${apiUrl}/api/events`, async (route) => {
    const body = route.request().postDataJSON() as { message: string };
    expect(body.message).toBe("eval completed");

    await route.fulfill({
      contentType: "application/json",
      json: {
        id: 4,
        message: body.message,
      },
    });
  });

  await page.goto("/");
  await page.getByLabel("Event message").fill("eval completed");
  await page.getByRole("button", { name: "Send" }).click();

  await expect(page.getByText("#4: eval completed")).toBeVisible();
  await expect(page.getByText("4").first()).toBeVisible();
  await expect(page.getByLabel("Event message")).toHaveValue("");
});

test("shows an error when backend status fails", async ({ page }) => {
  await page.route(`${apiUrl}/health`, async (route) => {
    await route.fulfill({
      contentType: "application/json",
      json: { error: "internal server error" },
      status: 500,
    });
  });

  await page.goto("/");

  await expect(
    page.getByText("backend returned an unhealthy response"),
  ).toBeVisible();
});
