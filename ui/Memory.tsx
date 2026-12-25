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
        label="Tự tối ưu JVM theo phiên chơi"
        on={value.adaptive}
        onChange={() => change({ adaptive: !value.adaptive })}
      />
      <p>
        Java 9 trở lên. RAM đã đặt là giới hạn trên. Lumen xét RAM trống, số
        luồng CPU và hai phiên gần nhất. Cần ít nhất 60 giây và 5 lần đo heap
        sau GC mỗi phiên.
      </p>
      {value.adaptive && (
        <p>
          Tự ghi GC cục bộ. Với Java 25 trở lên, Lumen thử header gọn khi dùng
          G1. Tắt tự tối ưu để quay về cấu hình thủ công.
        </p>
      )}
      <div className="line">
        <strong>Thu gom bộ nhớ</strong>
        <div className="tone-row">
          {["auto", "G1", "ZGC"].map((gc) => (
            <button
              key={gc}
              aria-pressed={value.gc === gc}
              onClick={() => change({ gc })}
            >
              {gc === "auto" ? "Tự động" : gc}
            </button>
          ))}
        </div>
      </div>
      <p>
        {value.gc === "ZGC"
          ? "Java 17 trở lên. Có thể giảm thời gian dừng GC, đổi lại có thể cần thêm CPU và RAM."
          : value.gc === "G1"
            ? "G1 cân bằng tốc độ xử lý và thời gian dừng."
            : value.adaptive
              ? "Ưu tiên G1 từ Java 17 khi có ít nhất 4 luồng CPU."
              : "JVM tự chọn bộ thu gom bộ nhớ."}
      </p>
      {!value.adaptive && (
        <>
          <Switch
            label="Header đối tượng gọn"
            on={value.compact}
            onChange={() => change({ compact: !value.compact })}
          />
          <p>
            Thử trên Java 25 trở lên. Có thể tiết kiệm heap cho một số kiểu đối
            tượng. Lumen kiểm tra hỗ trợ trước khi chơi.
          </p>
          <Switch
            label="Ghi thời gian dừng GC"
            on={value.gcLog}
            onChange={() => change({ gcLog: !value.gcLog })}
          />
          <p>
            Java 9 trở lên. Xem hai phiên gần nhất ở Hiệu năng. Ghi cục bộ, tối
            đa ba phiên, không cần cài mod.
          </p>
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
          <Activity /> Bộ nhớ Java
        </h3>
        <button disabled={busy} onClick={() => run("probeJava")}>
          Kiểm tra JVM
        </button>
      </div>
      <p>
        {i.adaptive ? "Tự tối ưu · tối đa " : ""}
        {i.ram} MiB · {i.gc && i.gc !== "auto" ? i.gc : "GC tự động"} ·{" "}
        {i.adaptive
          ? "Kiểm tra JVM để xem dự kiến"
          : i.compact
            ? "Yêu cầu header gọn"
            : "Header mặc định"}
      </p>
      <p>
        Kiểm tra cấu hình đã lưu mà không mở Minecraft. Lumen có thể tải Java
        tương thích nếu máy còn thiếu.
      </p>
      <div className="line">
        <strong>Hai phiên ghi GC gần nhất</strong>
        <button onClick={() => reload((t) => t + 1)}>
          <RefreshCw />
          Đọc lại
        </button>
      </div>
      {error ? (
        <p role="alert">{error}</p>
      ) : data.length ? (
        <>
          <div className="gc-pair">
            {data.map((r) => (
              <div key={r.stamp}>
                <strong>{new Date(r.stamp).toLocaleString("vi-VN")}</strong>
                <p>
                  MC {r.version} · Java {r.java} · {r.gc} · {r.ram} MiB
                </p>
                <p>
                  {r.adaptive && "Tự tối ưu · "}
                  {r.live != null && `Heap sau GC cao nhất ${r.live} MiB · `}
                  {r.compact ? "Header gọn" : "Header mặc định"} · Mốc log cuối{" "}
                  {Math.round(r.last)} giây
                </p>
                {[
                  ["Số lần dừng", r.count],
                  ["Tổng thời gian", r.total.toFixed(2) + " ms"],
                  ["Dài nhất", r.max == null ? "—" : r.max.toFixed(2) + " ms"],
                  [
                    "P95",
                    r.p95 == null ? "< 20 mẫu" : r.p95.toFixed(2) + " ms",
                  ],
                ].map(([k, v]) => (
                  <div className="line" key={k}>
                    <span>{k}</span>
                    <strong>{v}</strong>
                  </div>
                ))}
                {r.partial && (
                  <small>Log đã xoay vòng. Chỉ thống kê phần mới nhất.</small>
                )}
              </div>
            ))}
          </div>
          <p>
            Đo các lần JVM tạm dừng để thu gom bộ nhớ, bao gồm lúc khởi động. So
            sánh cùng thế giới, đường đi và thời lượng. Chỉ số này không đo FPS.
          </p>
        </>
      ) : (
        <p>
          {i.adaptive || i.gcLog
            ? "Hãy chơi bằng hồ sơ chính rồi quay lại sau khi thoát game."
            : "Bật ghi GC trong Cài đặt để so sánh cấu hình mà không cài mod."}
        </p>
      )}
      <button onClick={() => go("Cài đặt")}>Điều chỉnh Java và RAM</button>
    </div>
  );
}
