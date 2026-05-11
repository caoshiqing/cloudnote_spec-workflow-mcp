import { test, expect } from "@playwright/test";

const uniqueEmail = () => `e2e_${Date.now()}_${Math.random().toString(36).slice(2)}@example.com`;

test.describe("User Authentication E2E", () => {

  test("完整注册流程：填写表单 → 提交 → 跳转登录页", async ({ page }) => {
    await page.goto("/register");

    await page.fill('input[placeholder="2-20个字符"]', "测试用户");
    await page.fill('input[type="email"]', uniqueEmail());
    await page.fill('input[type="password"]', "password123");
    await page.selectOption("select", "1");

    await page.click('button[type="submit"]');

    await expect(page).toHaveURL(/\/login/);
  });

  test("完整登录流程：填写表单 → 提交 → 跳转主页", async ({ page }) => {
    const email = uniqueEmail();

    // 先注册
    await page.goto("/register");
    await page.fill('input[placeholder="2-20个字符"]', "登录测试");
    await page.fill('input[type="email"]', email);
    await page.fill('input[type="password"]', "password123");
    await page.selectOption("select", "0");
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL(/\/login/);

    // 再登录
    await page.fill('input[type="email"]', email);
    await page.fill('input[type="password"]', "password123");
    await page.click('button[type="submit"]');

    await expect(page).toHaveURL(/\/home/);
    await expect(page.locator("text=欢迎使用 CloudNote")).toBeVisible();
  });

  test("记住登录：勾选后关闭浏览器再打开，验证保持登录状态", async ({ page, context }) => {
    const email = uniqueEmail();

    // 注册
    await page.goto("/register");
    await page.fill('input[placeholder="2-20个字符"]', "记住我");
    await page.fill('input[type="email"]', email);
    await page.fill('input[type="password"]', "password123");
    await page.selectOption("select", "0");
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL(/\/login/);

    // 登录并勾选记住登录
    await page.fill('input[type="email"]', email);
    await page.fill('input[type="password"]', "password123");
    await page.check("#remember");
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL(/\/home/);

    // 模拟关闭再打开：新建页面访问 /home
    const newPage = await context.newPage();
    await newPage.goto("/home");
    await expect(newPage).toHaveURL(/\/home/);
    await expect(newPage.locator("text=欢迎使用 CloudNote")).toBeVisible();
  });

  test("路由守卫：未登录访问主页 → 重定向到登录页", async ({ page }) => {
    // 清除 localStorage
    await page.goto("/login");
    await page.evaluate(() => localStorage.clear());

    await page.goto("/home");
    await expect(page).toHaveURL(/\/login/);
  });

});
