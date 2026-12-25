import { memo, useEffect, useRef } from "react";
// Port of the procedural Lumen 0.3 banner, redrawn only when its size changes.
export const Scenery = memo(function Scenery() {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const el = ref.current!,
      p = el.getContext("2d", { alpha: false })!;
    function draw() {
      const w = el.clientWidth,
        h = el.clientHeight,
        d = Math.min(devicePixelRatio, 1.5);
      el.width = w * d;
      el.height = h * d;
      p.scale(d, d);
      for (let k = 0; k < 64; k++) {
        let a = k / 64;
        p.fillStyle =
          "rgb(" +
          [30 + a * 170, 65 + a * 128, 87 + a * 65].map(Math.floor).join(",") +
          ")";
        p.fillRect(0, h * a, w, h * 0.017 + 1);
      }
      function dot(x: number, y: number, r: number, c: string) {
        p.fillStyle = c;
        p.beginPath();
        p.arc(x, y, r, 0, Math.PI * 2);
        p.fill();
      }
      for (let n = 0; n < 48; n++)
        dot(
          (w * ((n * 37) % 107)) / 107,
          (h * ((n * 23) % 41)) / 100,
          n % 4 === 0 ? 1.25 : 0.7,
          "#ffffff96",
        );
      for (const r of [73, 56, 42]) dot(0.765 * w, 0.395 * h, r, "#ffcc8914");
      dot(0.765 * w, 0.395 * h, 34, "#ffdf9d");
      ["#4a7982", "#25565f", "#123640", "#0c252d"].forEach((c, n) => {
        p.fillStyle = c;
        for (let x = 0; x < w; x += 3) {
          const t = x / w,
            y =
              h *
              (0.46 +
                n * 0.14 +
                0.105 * Math.sin(t * 13 + n * 3) +
                0.055 * Math.cos(t * 34 + n) +
                0.015 * Math.sin(t * 163));
          p.fillRect(x, y, 4, h - y);
          if (n >= 2 && x % 12 === 0) {
            const ht = 12 + (1 + Math.cos(x * 37)) * (6 + n * 4);
            for (let k = 0; k < 3; k++) {
              const b = y + ht * k * 0.24,
                r = ht * (0.11 + 0.045 * k);
              p.beginPath();
              p.moveTo(x, b - ht);
              p.lineTo(x + r, b - 0.48 * ht + 4);
              p.lineTo(x - r, b - 0.48 * ht + 4);
              p.fill();
            }
          }
        }
      });
      const grad = p.createLinearGradient(0, 0, w / 1.55, 0);
      grad.addColorStop(0, "#0a1a23eb");
      grad.addColorStop(1, "#0a1a2300");
      p.fillStyle = grad;
      p.fillRect(0, 0, w, h);
    }
    const ro = new ResizeObserver(draw);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  return (
    <canvas
      ref={ref}
      aria-hidden
      className="absolute inset-0 size-full pointer-events-none"
    />
  );
});
