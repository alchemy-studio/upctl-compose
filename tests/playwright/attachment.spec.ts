import { test, expect, type Page } from "@playwright/test";

const BASE_URL = "http://localhost:8088";

async function loginAndGetJwt(page: Page): Promise<string> {
  await page.goto(`${BASE_URL}/login`);
  await page.waitForSelector('input[placeholder="用户名"]');
  await page.locator('input[placeholder="用户名"]').fill("demo");
  await page.locator('input[placeholder="密码"]').fill("demo123");
  await page.locator('button:has-text("登录")').click();
  await page.waitForFunction(
    () => !!window.localStorage.getItem("Authorization"),
    { timeout: 10_000 },
  );
  return page.evaluate(() => window.localStorage.getItem("Authorization") || "");
}

async function spaNavigate(page: Page, path: string) {
  await page.evaluate((p) => {
    const app = (document.querySelector("#app") as any)?.__vue_app__;
    if (app?.config?.globalProperties?.$router) {
      app.config.globalProperties.$router.push(p);
    } else {
      window.location.href = p;
    }
  }, path);
}

test.describe("Attachment rendering", () => {
  test("file attachment renders as box with icon + filename + download button", async ({ page }) => {
    const jwt = await loginAndGetJwt(page);
    expect(jwt).toBeTruthy();

    const ticketNum: number = await page.evaluate(
      async ({ url, jwt }) => {
        const resp = await fetch(url, {
          method: "POST",
          headers: {
            Authorization: jwt,
            "Content-Type": "application/json",
            Accept: "application/json",
          },
          body: JSON.stringify({
            title: "E2E attachment test " + Date.now(),
            body: "Test attachment [test.pdf](/api/v2/upctl/api/attachment/test.pdf?token=demo123)",
          }),
        });
        const data = await resp.json();
        return data?.d?.number || 0;
      },
      { url: `${BASE_URL}/api/v2/upctl/api/tickets`, jwt },
    );
    expect(ticketNum).toBeGreaterThan(0);

    await spaNavigate(page, `/tickets/${ticketNum}`);

    const box = page.locator(".file-attachment-box");
    await expect(box).toBeVisible({ timeout: 10000 });
    await expect(page.locator(".file-attachment-icon")).toBeVisible();
    await expect(page.locator(".file-attachment-name")).toContainText("test.pdf");
    await expect(page.locator(".file-attachment-meta")).toContainText("PDF");

    const href = await page.locator(".file-attachment-dl").getAttribute("href");
    expect(href).toContain("token=");
    expect(href).toContain("test.pdf");
  });
});
