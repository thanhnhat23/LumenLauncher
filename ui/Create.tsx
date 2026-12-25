import { tr } from "./i18n";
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
  release: tr("release"),
  snapshot: tr("snapshot"),
  experiment: tr("experimental"),
  old_beta: tr("beta"),
  old_alpha: tr("alpha"),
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
          ? tr("no_compatible_build_for_minecraft") + version
          : v.offline
            ? tr("saved_list")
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
          say(previous ? tr("using_cached_data") : String(e));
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
        <strong aria-current={step}>{tr("2_loader_and_name")}</strong>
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
                aria-label={tr("find_version")}
                placeholder={tr("search_versions_e_g_1_21")}
                value={filter}
                onChange={(e) => search(e.target.value)}
              />
            </label>
          </div>
          <div className="choices versions" key={group + filter}>
            {loading ? (
              <p>{tr("loading_list")}</p>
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
                  {v === data?.groups[group][0] && (
                    <small>{tr("latest")}</small>
                  )}
                  {chosen === v && <Check />}
                </button>
              ))
            ) : (
              <p>
                {data
                  ? tr("no_matching_versions")
                  : tr("list_unavailable_lumen_will_retry_when")}
              </p>
            )}
          </div>
          <small>
            {data?.offline
              ? tr("using_cached_data")
              : visible.length + tr("versions")}{" "}
            ·{" "}
            {legacy
              ? tr("open_older_applets_in_prism")
              : editing
                ? tr("select_a_version_for_this_instance")
                : tr("create_separately_and_keep_the_original")}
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
            {tr("continue")} {chosen}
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
                {loader} {tr("loader")} {loading ? tr("loading") : build}{" "}
                {message}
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
                        <small>{tr("recommended")}</small>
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
              {tr("instance_name")}
              <input
                placeholder={title}
                value={name}
                onChange={(e) => rename(e.target.value)}
              />
            </label>
          )}
          <p>
            {legacy
              ? tr("create_a_shared_instance_open_liteloader")
              : tr("choose_the_correct_java_version_in")}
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
            {editing ? tr("review_changes") : tr("create_instance")}
          </button>
        </>
      )}
    </div>
  );
}
