import { useState, useEffect } from "react";
import { Check, ChevronRight, ChevronLeft, Search } from "lucide-react";
import {
  savedGames,
  savedBuilds,
  subscribe,
  builds,
  type Group,
} from "./catalog";
import { type Screen } from "./api";
const groups = {
  release: "Release",
  snapshot: "Snapshot",
  experiment: "Thử nghiệm",
  old_beta: "Beta",
  old_alpha: "Alpha",
};
const loaders = [
  "Vanilla",
  "Fabric",
  "Quilt",
  "Forge",
  "NeoForge",
  "LiteLoader",
];
export function Create({
  editing = false,
  run,
  notify,
  busy,
  close,
}: Pick<Screen, "run" | "notify" | "busy"> & {
  close: () => void;
  editing?: boolean;
}) {
  const [data, set] = useState(savedGames),
    [loading, load] = useState(!data),
    [version, select] = useState(""),
    [group, change] = useState<Group>("release"),
    [filter, search] = useState(""),
    [name, rename] = useState(""),
    [step, next] = useState(false);
  const [loader, choose] = useState("Vanilla"),
    [items, list] = useState<import("./catalog").Builds["items"]>([]),
    [build, pick] = useState(""),
    [message, say] = useState(""),
    [tick, bump] = useState(0);
  useEffect(
    () =>
      subscribe((v) => {
        set(v);
        if (!step) load(false);
        bump((n) => n + 1);
      }),
    [step],
  );
  useEffect(() => {
    if (!step || loader === "Vanilla") return;
    let live = true;
    const previous = savedBuilds(loader, version);
    function show(v: import("./catalog").Builds) {
      list(v.items);
      pick((old) =>
        v.items.some((x) => x.version === old)
          ? old
          : v.items[0]?.version || "",
      );
      say(
        !v.items.length
          ? "Không có bản tương thích với Minecraft " + version
          : v.offline
            ? "Danh sách đã lưu"
            : "",
      );
      load(false);
    }
    if (previous) show(previous);
    else load(true);
    builds(loader, version)
      .then((v) => {
        if (live) show(v);
      })
      .catch((e) => {
        if (live) {
          say(previous ? "Đang dùng dữ liệu đã lưu" : String(e));
          load(false);
        }
      });
    return () => {
      live = false;
    };
  }, [step, version, loader, tick]);
  const title = (loader === "Vanilla" ? "Minecraft" : loader) + " " + version;
  const visible = (data?.groups[group] || []).filter((v) =>
    v.toLowerCase().includes(filter.toLowerCase().trim()),
  );
  const chosen = visible.includes(version) ? version : visible[0] || "";
  const legacy = group.startsWith("old_") || loader === "LiteLoader";
  return (
    <div className="wizard">
      <div className="steps">
        <strong aria-current={!step}>1 · Minecraft</strong>
        <ChevronRight />
        <strong aria-current={step}>2 · Loader và tên</strong>
      </div>
      {!step ? (
        <>
          <div className="segments game-types">
            {(Object.keys(groups) as Group[]).map((k) => (
              <button
                disabled={loading}
                key={k}
                aria-pressed={group === k}
                onClick={() => {
                  change(k);
                  search("");
                  select(data?.groups[k]?.[0] || "");
                }}
              >
                {groups[k]}
              </button>
            ))}
          </div>
          <div className="line">
            <label className="search flex-1">
              <Search />
              <input
                autoFocus
                aria-label="Tìm phiên bản"
                placeholder="Tìm phiên bản, ví dụ 1.21"
                value={filter}
                onChange={(e) => search(e.target.value)}
              />
            </label>
          </div>
          <div className="choices versions" key={group + filter}>
            {loading ? (
              <p>Đang tải danh sách…</p>
            ) : visible.length ? (
              visible.map((v) => (
                <button
                  key={v}
                  aria-pressed={v === chosen}
                  onClick={() => select(v)}
                >
                  <span>{v}</span>
                  <small className="date">
                    {data?.dates?.[v]?.split("-").reverse().join("/")}
                  </small>
                  {v === data?.groups[group][0] && <small>Mới nhất</small>}
                  {chosen === v && <Check />}
                </button>
              ))
            ) : (
              <p>
                {data
                  ? "Không có phiên bản phù hợp."
                  : "Chưa có danh sách. Lumen sẽ tự thử lại khi có mạng."}
              </p>
            )}
          </div>
          <small>
            {data?.offline
              ? "Đang dùng dữ liệu đã lưu"
              : visible.length + " phiên bản"}{" "}
            ·{" "}
            {legacy
              ? "Bản applet cũ cần mở bằng Prism."
              : editing
                ? "Chọn bản game cho instance hiện tại."
                : "Tạo riêng, giữ nguyên instance cũ."}
          </small>
          <button
            className="primary"
            disabled={!chosen || loading}
            onClick={() => {
              select(chosen);
              choose("Vanilla");
              pick("");
              next(true);
            }}
          >
            Tiếp tục · {chosen}
            <ChevronRight />
          </button>
        </>
      ) : (
        <>
          <div className="line">
            <button
              onClick={() => {
                next(false);
                load(false);
              }}
            >
              <ChevronLeft />
              Minecraft {version}
            </button>
          </div>
          <div className="segments game-loaders">
            {loaders.map((v) => (
              <button
                key={v}
                aria-pressed={loader === v}
                onClick={() => {
                  if (loader !== v) {
                    choose(v);
                    pick("");
                    list([]);
                    load(v !== "Vanilla");
                    say("");
                  }
                }}
              >
                {v}
              </button>
            ))}
          </div>
          {loader !== "Vanilla" && (
            <>
              <small>
                {loader} Loader · {loading ? "Đang tải…" : build} {message}
              </small>
              {!!items.length && (
                <div className="choices loaders" key={loader}>
                  {items.map((v) => (
                    <button
                      key={v.version}
                      aria-pressed={build === v.version}
                      onClick={() => pick(v.version)}
                    >
                      {v.version}
                      {v.recommended ? (
                        <small>Đề xuất</small>
                      ) : v.kind && v.kind !== "release" ? (
                        <small>{v.kind}</small>
                      ) : null}
                      {build === v.version && <Check />}
                    </button>
                  ))}
                </div>
              )}
            </>
          )}
          {!editing && (
            <label>
              Tên instance
              <input
                placeholder={title}
                value={name}
                onChange={(e) => rename(e.target.value)}
              />
            </label>
          )}
          <p>
            {legacy
              ? "Tạo instance dùng chung. Với LiteLoader hoặc applet cũ, mở bằng Prism."
              : "Chọn đúng Java cho bản game trong Cài đặt."}
          </p>
          <button
            className="primary"
            disabled={busy || loading || (loader !== "Vanilla" && !build)}
            onClick={async () => {
              if (
                await run(
                  "create",
                  { name: name.trim() || title, version, loader, build },
                  true,
                )
              )
                close();
            }}
          >
            {editing ? "Xem thay đổi" : "Tạo instance"}
          </button>
        </>
      )}
    </div>
  );
}
