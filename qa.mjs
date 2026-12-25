import { preview } from "vite";
import { chromium } from "playwright-core";
import assert from "node:assert/strict";
import { mkdirSync, readFileSync } from "node:fs";

const locales = ["en", "ja", "ko", "vi"];
for (const domain of ["ui", "rust"]) {
  const read = (lang) =>
    JSON.parse(
      readFileSync("locales/" + domain + "/" + lang + ".json", "utf8"),
    );
  const base = read("en");
  const slots = (s) => s.match(/\{[^{}]*\}/g) ?? [];
  for (const lang of locales) {
    const data = read(lang);
    assert.deepEqual(Object.keys(data).sort(), Object.keys(base).sort());
    for (const key in base) {
      assert.ok(data[key].trim(), [lang, domain, key].join("/"));
      assert.deepEqual(
        slots(data[key]),
        slots(base[key]),
        [lang, domain, key].join("/"),
      );
    }
  }
}
async function checkWebsite(browser) {
  const site = await browser.newPage();
  const errors = [];
  site.on("pageerror", (e) => errors.push(e.message));
  await site.goto(new URL("./website/index.html", import.meta.url).href);
  const titles = new Set();
  for (const lang of locales) {
    if (lang !== "en") await site.locator("#language").selectOption(lang);
    await site.waitForFunction(
      (id) => document.documentElement.lang === id,
      lang,
    );
    await site.waitForLoadState("load");
    titles.add(await site.title());
    for (const width of [320, 390, 768, 1280]) {
      await site.setViewportSize({ width, height: 800 });
      const overflow = await site.evaluate(
        () => document.documentElement.scrollWidth - innerWidth,
      );
      assert.ok(overflow <= 0, lang + " " + width + " overflow " + overflow);
    }
    for (const button of await site.locator("[data-img]").all()) {
      await button.click();
      await site.locator("#view").evaluate((img) => img.decode());
    }
  }
  assert.equal(titles.size, 4);
  assert.deepEqual(errors, []);
  await site.close();
}

mkdirSync("target/qa", { recursive: true });
const server = await preview({
  preview: { host: "127.0.0.1", port: 4291, strictPort: true },
});
let browser;
try {
  browser = await chromium.launch({
    channel: "msedge",
    headless: true,
    args: ["--disable-gpu"],
  });
  const page = await browser.newPage({ viewport: { width: 940, height: 640 } });

  page.setDefaultTimeout(12000);
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message) && console.log(e.message));
  await page.addInitScript(() => {
    window.ops = [];
    window.__TAURI_INTERNALS__ = {
      metadata: {
        currentWindow: { label: "main" },
        currentWebview: { label: "main" },
      },
      invoke: async (cmd, { op, args } = {}) => {
        window.ops.push(op || cmd);
        if (op === "search")
          return [
            {
              project_id: "test",
              title:
                args.source + " " + args.kind + " " + (args.query || "popular"),
              description: "Chi tiết dự án",
              author: "Test",
              downloads: 123,
              icon_url: "https://cdn.modrinth.com/test.png",
            },
          ];
        return (
          {
            gcHistory: [1, 2].map((n) => ({
              stamp: 1700000000000 + n * 1000,
              version: "26.2",
              java: 25,
              gc: "G1",
              ram: 4096,
              compact: n === 2,
              count: 24,
              total: 176,
              max: 15,
              p95: 13,
              last: 400,
            })),
            projectDetails: {
              title: "Test Shader",
              summary: "A shader",
              body: "<h2>Lighting</h2><script>throw 1</script><p>Sky lighting</p>",
              license: "MIT",
              authors: ["Lumen"],
              gallery: [
                { url: "https://cdn.modrinth.com/test.png", title: "Sunset" },
              ],
            },
            releases: [],
            packSearch: [
              {
                id: "test",
                name: "Lumen Test Pack",
                summary: "Một gói cài đặt dùng để thử nghiệm",
              },
            ],
            packVersions: { rows: [{ key: "1", name: "v1", mc: "1.20.1" }] },
            packPreview: {
              count: 42,
              size: 8900000,
              mc: "1.20.1",
              loader: "Fabric",
              build: "0.16.7",
            },
            list: {
              instances: [
                {
                  id: "one",
                  name: "Fabric",
                  version: "26.2",
                  loader: "Fabric",
                  seconds: 60,
                  java: "javaw.exe",
                  ram: 4096,
                  width: 1200,
                  height: 720,
                },
              ],
              profiles: ["Local"],
              archived: [],
            },
            mods: Array.from({ length: 120 }, (_, j) => ({
              title: "Mod " + j,
              id: "mod" + j,
              file: j + ".jar",
              active: j !== 1,
              deps: [],
              version: "1",
            })),
            versions: {
              groups: {
                snapshot: ["26.3-snapshot-1"],
                release: [
                  ...(window.newBuild ? ["26.5"] : []),
                  "26.4.1",
                  "26.4",
                  "26.3",
                  "26.2",
                  "26.1.2",
                  "26.1.1",
                  "1.21.1",
                ],
              },
            },
            cfReady: true,
            loaders: { items: [{ version: "0.20.1" }, { version: "0.19.3" }] },
            dashboard: {
              worlds: [{ name: "Test world", date: 1700000000 }],
              count: 1,
              packs: 35,
              shaders: 3,
              shots: 0,
              components: [{ id: "net.minecraft", version: "26.2" }],
              iris: { pack: "shader.zip", active: true },
            },
            servers: [],
            workspace: { notes: "", servers: [] },
            logList: ["logs/latest.log"],
            logTail: "hello 1\nWARN hello 2",
            files: [],
            performance: {
              iris: { active: true, pack: "test.zip" },
              profiles: [],
              current: [],
              stats: "",
            },
            diagnostics: { log: "", alerts: [] },
          }[op] || ""
        );
      },
    };
  });
  await page.route("https://cdn.modrinth.com/test.png", (route) =>
    route.fulfill({
      contentType: "image/png",
      body: Buffer.from(
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=",
        "base64",
      ),
    }),
  );
  await page.goto("http://127.0.0.1:4291");
  await page.getByRole("button", { name: "Play now", exact: true }).waitFor();
  assert.equal(await page.locator("html").getAttribute("lang"), "en");
  await page.evaluate(() => (localStorage.lumenLocale = "unknown"));
  await page.reload();
  for (const [id, label, play] of [
    ["en", "", "Play now"],
    ["ja", "日本語", "今すぐプレイ"],
    ["ko", "한국어", "지금 플레이"],
    ["vi", "Tiếng Việt", "Chơi ngay"],
  ]) {
    if (label) {
      await page.locator(".language-picker").click();
      await page.getByRole("menuitem", { name: label, exact: true }).click();
    }
    await page.getByRole("button", { name: play, exact: true }).waitFor();
    assert.equal(await page.locator("html").getAttribute("lang"), id);
    if (label)
      assert.equal(await page.evaluate(() => localStorage.lumenLocale), id);
    await page.waitForTimeout(350);
    await page.screenshot({ path: "target/qa/home-" + id + ".png" });
    if (id === "en") {
      const press = (name) =>
        page.getByRole("button", { name, exact: true }).first().click();
      await press("Manage");
      await page.locator(".entry").first().waitFor();
      await press("Minecraft log");
      await page.getByLabel("Filter logs").fill("hello");
      await page.waitForTimeout(350);
      await page.screenshot({ path: "target/qa/en-log.png" });
      await press("Library");
      await press("Create instance");
      await page.getByText("Latest").waitFor();
      await page.waitForTimeout(350);
      await page.screenshot({ path: "target/qa/en-wizard.png" });
      await page.reload();
    }
  }
  const click = (name) =>
    page.getByRole("button", { name, exact: true }).first().click();
  const esc = async () => {
    await page.getByRole("dialog").waitFor();
    await page.waitForTimeout(250);
    await page.keyboard.press("Escape");
    await page.getByRole("dialog").waitFor({ state: "hidden" });
  };
  await page.getByRole("button", { name: "Chơi ngay" }).waitFor();
  await page.waitForTimeout(400);
  await page.screenshot({ path: "target/qa/qa-start.png" });
  await click("Quản lý");
  await page.locator(".entry").first().waitFor();
  assert.ok((await page.locator(".entry").count()) < 25);
  await page
    .locator(".modscroll")
    .evaluate((el) => (el.scrollTop = el.scrollHeight));
  await page.getByLabel("Chi tiết Mod 119", { exact: true }).waitFor();
  await click("Trạng thái mod");
  await page.getByRole("menuitem", { name: "Đã tắt" }).click();
  await page.getByLabel("Chi tiết Mod 1", { exact: true }).waitFor();
  await page.getByRole("switch").first().click();
  await page.getByText("Xác nhận").waitFor();
  await esc();
  await page.waitForTimeout(320);
  await page.screenshot({ path: "target/qa/qa-mods.png" });
  await click("Tùy chọn khởi chạy");
  await page.getByRole("dialog").waitFor();
  await page.waitForTimeout(300);
  await page.screenshot({ path: "target/qa/qa-options.png" });
  await esc();
  for (const name of ["Thế giới", "Gói tài nguyên", "Shader", "Ảnh chụp"]) {
    await click(name);
    await click("Về mod");
  }
  await click("Nhật ký Minecraft");
  await page.getByLabel("Lọc nhật ký").fill("hello");
  await page.screenshot({ path: "target/qa/qa-log.png" });
  await click("Xem trước khi chia sẻ");
  await page.locator("textarea.review").waitFor();
  await esc();
  assert.equal(
    await page.evaluate(() => window.ops.includes("shareLog")),
    false,
  );
  await click("Ghi chú");
  await page.getByLabel("Ghi chú", { exact: true }).fill("Testing");
  await click("Lưu ghi chú");
  await click("Máy chủ");
  await page.getByLabel("Tên máy chủ").fill("Test");
  await click("Phiên bản");
  await page.getByText("Kiểm tra thư viện").waitFor();
  await click("Đổi phiên bản / loader");
  await page.getByRole("dialog").waitFor();
  await esc();
  await page.getByText("Kiểm tra thư viện").waitFor();
  await page.setViewportSize({ width: 1220, height: 780 });
  await page.screenshot({ path: "target/qa/qa-version.png" });
  await page.setViewportSize({ width: 940, height: 640 });
  await click("Thư viện");
  await page.waitForTimeout(320);
  await page.screenshot({ path: "target/qa/qa-library.png" });
  assert.ok(await page.evaluate(() => window.ops.includes("versions")));
  await click("Tạo instance");
  assert.equal(await page.getByRole("button", { name: "Đồng bộ" }).count(), 0);
  await page.getByText("Mới nhất").waitFor();
  await page.waitForTimeout(320);
  await page.screenshot({ path: "target/qa/qa-wizard.png" });
  assert.equal(await page.locator("select").count(), 0);
  await click("26.2");
  await page.evaluate(() => {
    window.newBuild = true;
    window.dispatchEvent(new Event("online"));
  });
  await page.getByText("26.5", { exact: true }).waitFor();
  await page.getByText("Tiếp tục · 26.2", { exact: true }).waitFor();
  await click("Snapshot");
  await page.getByText("26.3-snapshot-1", { exact: true }).waitFor();
  await click("Release");
  await page.getByLabel("Tìm phiên bản").fill("26.2");
  await click("26.2");
  await click("Tiếp tục · 26.2");
  await page
    .getByRole("dialog")
    .getByRole("button", { name: "Fabric", exact: true })
    .click();
  await click("0.19.3");
  assert.equal(await page.getByRole("button", { name: "Đồng bộ" }).count(), 0);
  await page.evaluate(() => window.dispatchEvent(new Event("online")));
  await page.waitForTimeout(200);
  await page.screenshot({ path: "target/qa/qa-loaders.png" });
  await page.getByText("Fabric Loader · 0.19.3").waitFor();
  await page.getByRole("dialog").waitFor();
  await esc();
  for (const source of ["ATLauncher", "FTB", "Technic"]) {
    await click("Tạo instance");
    await click(source);
    await page.getByText("Lumen Test Pack").click();
    await page.getByText("v1", { exact: true }).click();
    await page.getByText("Tải và cài đặt").waitFor();
    await page.waitForTimeout(220);
    await page.screenshot({ path: "target/qa/qa-packs.png" });
    await click("Tải và cài đặt");
    await page.getByRole("dialog").waitFor({ state: "hidden" });
  }
  assert.equal(
    await page.evaluate(
      () => window.ops.filter((x) => x === "installPack").length,
    ),
    3,
  );
  assert.equal(
    await page.evaluate(() => window.ops.includes("providers")),
    false,
  );
  for (const name of ["Khám phá", "Hiệu năng", "Cài đặt"]) {
    await click(name);
    await page.getByRole("heading", { name, exact: true }).waitFor();
    assert.equal(
      await page
        .locator(".pages")
        .evaluate((el) => el.scrollWidth > el.clientWidth),
      false,
      name,
    );
  }
  await page.getByText("Header đối tượng gọn").waitFor();
  const adaptive = page.getByRole("switch", {
    name: "Tự tối ưu JVM theo phiên chơi",
  });
  await adaptive.click();
  await page.getByText("Tự ghi GC cục bộ.", { exact: false }).waitFor();
  assert.equal(await page.getByText("Header đối tượng gọn").count(), 0);
  await adaptive.click();
  await page.getByText("Header đối tượng gọn").waitFor();
  await click("Tài khoản và skin");
  await click("Skin offline");
  await page.getByText("Chọn PNG trên máy").waitFor();
  await click("Microsoft");
  await page.getByText("Đăng nhập bằng Microsoft").waitFor();
  await esc();
  await click("Khám phá");
  await page.getByText("modrinth 0 popular").waitFor();
  await page.getByLabel("Tìm nội dung").fill("sodium");
  await page.getByText("modrinth 0 sodium").waitFor();
  await page.getByLabel("Tìm nội dung").fill("");
  await click("CurseForge");
  await page.getByText("curse 0 popular").waitFor();
  await click("Shader");
  await page.getByText("curse 3 popular").waitFor();
  await page.getByText("Chi tiết dự án").waitFor();
  assert.equal(await page.locator(".project img").count(), 1);
  await page.getByText("Mở CurseForge", { exact: true }).waitFor();
  await click("Xem chi tiết");
  await page.getByText("Sky lighting").waitFor();
  assert.equal(await page.locator(".project-copy script").count(), 0);
  await page.screenshot({ path: "target/qa/qa-project.png" });
  await page
    .locator(".pd-summary p")
    .evaluate((e) => (e.textContent = "Long project description ".repeat(24)));
  for (const width of [940, 1121, 1200, 1440]) {
    await page.setViewportSize({ width, height: 640 });
    assert.ok(
      await page.evaluate(() => {
        const box = (s) => document.querySelector(s).getBoundingClientRect();
        return (
          box(".pd-summary p").bottom < box(".pd-tabs").top &&
          box(".pd-tabs").bottom < box(".project-columns").top &&
          [".pd-tabs", ".pd-summary", ".pages", ".pd-info"].every((s) => {
            const el = document.querySelector(s);
            return el.clientWidth >= el.scrollWidth;
          })
        );
      }),
      "project layout " + width,
    );
  }
  await page.setViewportSize({ width: 940, height: 640 });
  await click("Thư viện ảnh · 1");
  await click("Xem ảnh 1");
  await esc();
  await click("Giấy phép");
  await page.getByText("MIT", { exact: true }).waitFor();
  await click("Chọn phiên bản");
  await page.getByText(/Không có tệp tương thích/).waitFor();
  await page.keyboard.press("Escape");
  await page.getByText("curse 3 popular").waitFor();
  await click("Hiệu năng");
  await page.getByText("Tắt shader", { exact: true }).waitFor();
  await page.getByText("13.00 ms").first().waitFor();
  await page.waitForTimeout(350);
  await page.screenshot({ path: "target/qa/qa-memory.png" });
  await click("Kiểm tra JVM");
  await page.waitForFunction(() => window.ops.includes("probeJava"));
  await click("Chơi");
  await page.getByRole("button", { name: "Chơi ngay", exact: true }).click();
  await page.waitForFunction(() => window.ops.includes("plugin:window|close"));
  assert.deepEqual(errors, []);
  await checkWebsite(browser);
  console.log(
    "PASS 120 mods, scroll, filter, switch, dialogs, files, navigation, close on play (mock IPC)",
  );
} finally {
  await browser?.close();
  await server.close();
}
