import { tr, locale } from "./i18n";
import { useState, useEffect } from "react";
import { call, type Screen } from "./api";
import { Switch } from "./shared";
import { Activity, RefreshCw } from "lucide-react";
type Options = {
  adaptive: boolean;
  gc: string;
  compact: boolean;
  gcLog: boolean;
};
type Stats = {
  adaptive?: boolean;
  live?: number;
  stamp: number;
  version: string;
  java: number;
  gc: string;
  ram: number;
  compact: boolean;
  count: number;
  max?: number;
  total: number;
  p95?: number;
  partial: boolean;
  last: number;
};
export function MemoryOptions({
  value,
  change,
}: {
  value: Options;
  change: (s: Partial<Options>) => void;
}) {
  return (
    <section className="jvm-options">
      <Switch
        label={tr("tune_jvm_from_play_sessions")}
        on={value.adaptive}
        onChange={() => change({ adaptive: !value.adaptive })}
      />
      <p>{tr("java_9_uses_your_ram_cap")}</p>
      {value.adaptive && <p>{tr("logs_gc_locally_and_tests_compact")}</p>}
      <div className="line">
        <strong>{tr("garbage_collector")}</strong>
        <div className="tone-row">
          {["auto", "G1", "ZGC"].map((gc) => (
            <button
              key={gc}
              aria-pressed={value.gc === gc}
              onClick={() => change({ gc })}
            >
              {gc === "auto" ? tr("automatic") : gc}
            </button>
          ))}
        </div>
      </div>
      <p>
        {value.gc === "ZGC"
          ? tr("java_17_shorter_gc_pauses_may")
          : value.gc === "G1"
            ? tr("g1_balances_throughput_and_pause_times")
            : value.adaptive
              ? tr("prefers_g1_on_java_17_with")
              : tr("the_jvm_selects_the_collector")}
      </p>
      {!value.adaptive && (
        <>
          <Switch
            label={tr("compact_object_headers")}
            on={value.compact}
            onChange={() => change({ compact: !value.compact })}
          />
          <p>{tr("try_on_java_25_may_reduce")}</p>
          <Switch
            label={tr("log_gc_pauses")}
            on={value.gcLog}
            onChange={() => change({ gcLog: !value.gcLog })}
          />
          <p>{tr("java_9_stores_up_to_three")}</p>
        </>
      )}
    </section>
  );
}
export function HistoryGC({
  i,
  run,
  go,
  busy,
}: Pick<Screen, "i" | "run" | "go" | "busy">) {
  const [data, set] = useState<Stats[]>([]),
    [error, fail] = useState(""),
    [tick, reload] = useState(0);
  useEffect(() => {
    let live = true;
    fail("");
    call<Stats[]>("gcHistory", i.id)
      .then((v) => {
        if (live) set(Array.isArray(v) ? v : []);
      })
      .catch((e) => {
        if (live) fail(String(e));
      });
    return () => {
      live = false;
    };
  }, [i.id, tick]);
  return (
    <div className="panel jvm-options">
      <div className="line">
        <h3>
          <Activity /> {tr("java_memory")}
        </h3>
        <button disabled={busy} onClick={() => run("probeJava")}>
          {tr("check_jvm")}
        </button>
      </div>
      <p>
        {i.adaptive ? tr("adaptive_up_to") : ""}
        {i.ram} MiB · {i.gc && i.gc !== "auto" ? i.gc : tr("automatic_gc")} ·{" "}
        {i.adaptive
          ? tr("check_jvm_for_estimates")
          : i.compact
            ? tr("compact_headers_requested")
            : tr("default_headers")}
      </p>
      <p>{tr("check_saved_settings_without_launching_minecraft")}</p>
      <div className="line">
        <strong>{tr("last_two_gc_sessions")}</strong>
        <button onClick={() => reload((t) => t + 1)}>
          <RefreshCw />
          {tr("refresh")}
        </button>
      </div>
      {error ? (
        <p role="alert">{error}</p>
      ) : data.length ? (
        <>
          <div className="gc-pair">
            {data.map((r) => (
              <div key={r.stamp}>
                <strong>{new Date(r.stamp).toLocaleString(locale)}</strong>
                <p>
                  MC {r.version} · Java {r.java} · {r.gc} · {r.ram} MiB
                </p>
                <p>
                  {r.adaptive && tr("adaptive")}
                  {r.live != null &&
                    `${tr("peak_post_gc_heap")}${r.live} MiB · `}
                  {r.compact ? tr("compact_headers") : tr("default_headers")}{" "}
                  {tr("last_log_at")} {Math.round(r.last)} {tr("seconds")}
                </p>
                {[
                  [tr("pauses"), r.count],
                  [tr("total_time"), r.total.toFixed(2) + " ms"],
                  [
                    tr("longest"),
                    r.max == null ? "—" : r.max.toFixed(2) + " ms",
                  ],
                  [
                    "P95",
                    r.p95 == null ? tr("20_samples") : r.p95.toFixed(2) + " ms",
                  ],
                ].map(([k, v]) => (
                  <div className="line" key={k}>
                    <span>{k}</span>
                    <strong>{v}</strong>
                  </div>
                ))}
                {r.partial && (
                  <small>{tr("log_rotated_only_the_latest_segment")}</small>
                )}
              </div>
            ))}
          </div>
          <p>{tr("measures_gc_pauses_including_startup_compare")}</p>
        </>
      ) : (
        <p>
          {i.adaptive || i.gcLog
            ? tr("play_with_your_main_profile_and")
            : tr("enable_gc_logging_in_settings_to")}
        </p>
      )}
      <button onClick={() => go("settings")}>
        {tr("adjust_java_and_ram")}
      </button>
    </div>
  );
}
