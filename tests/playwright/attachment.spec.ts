import { test, expect, type Page } from "@playwright/test";
import * as crypto from "crypto";

const BASE_URL = "http://localhost:8088";

function generateJwt(): string {
  const jwtKey = process.env.JWT_KEY || "upctl-dev-jwt-key-change-in-production";
  const htyToken = {
    token_id: "e2e-attachment-test",
    hty_id: null,
    app_id: null,
    ts: new Date().toISOString().replace(/\.\d+Z$/, "Z"),
    roles: [{ role_key: "ADMIN" }],
    tags: [],
    current_org_id: null,
    current_org_role_keys: null,
    current_department_id: null,
  };
  const now = Math.floor(Date.now() / 1000);
  const payload = { sub: JSON.stringify(htyToken), exp: now + 3600, iat: now };
  const b64 = (o: object) =>
    Buffer.from(JSON.stringify(o)).toString("base64url").replace(/=+$/, "");
  const header = b64({ alg: "HS256", typ: "JWT" });
  const body = b64(payload);
  const sig = crypto
    .createHmac("sha256", jwtKey)
    .update(`${header}.${body}`)
    .digest("base64url")
    .replace(/=+$/, "");
  return `${header}.${body}.${sig}`;
}

async function loginViaForm(page: Page) {
  await page.goto(`${BASE_URL}/login`);
  await page.waitForSelector('input[placeholder="用户名"]');
  await page.locator('input[placeholder="用户名"]').fill("demo");
  await page.locator('input[placeholder="密码"]').fill("demo123");
  await page.locator('button:has-text("登录")').click();
  await page.waitForFunction(
    () => !!window.localStorage.getItem("Authorization"),
    { timeout: 10_000 },
  );
}

test.describe("Attachment rendering", () => {
  test("file attachment renders as box with icon + filename + download button", async ({ page }) => {
    const token = generateJwt();
    const createResp = await page.request.post(BASE_URL + "/api/v2/upctl/api/tickets", {
      headers: { Authorization: token, "Content-Type": "application/json" },
      data: {
        title: "E2E attachment test " + Date.now(),
        body: "Test attachment [test.pdf](/api/v2/upctl/api/attachment/test.pdf?token=demo123)",
      },
    });
    const createData = await createResp.json();
    const ticketNum = createData.d?.number ?? createData.number;
    expect(ticketNum).toBeGreaterThan(0);

    await loginViaForm(page);
    await page.goto(BASE_URL + "/tickets/" + ticketNum, { waitUntil: "networkidle" });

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
