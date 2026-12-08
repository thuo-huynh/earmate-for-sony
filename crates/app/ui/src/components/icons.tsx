// Line icons, drawn to match each other. Decorative: the text next to them carries the meaning.
import type { SVGProps } from "react";

const base = (p: SVGProps<SVGSVGElement>) => ({
  width: 22, height: 22, viewBox: "0 0 24 24", fill: "none", stroke: "currentColor",
  strokeWidth: 1.8, strokeLinecap: "round" as const, strokeLinejoin: "round" as const, "aria-hidden": true, ...p,
});

export const Headphones = (p: SVGProps<SVGSVGElement>) => (
  <svg {...base(p)}><path d="M4 15v-3a8 8 0 0 1 16 0v3" /><rect x="3" y="14" width="4" height="7" rx="1.5" /><rect x="17" y="14" width="4" height="7" rx="1.5" /></svg>
);
export const Sliders = (p: SVGProps<SVGSVGElement>) => (
  <svg {...base(p)}><path d="M6 4v16M12 4v16M18 4v16" /><circle cx="6" cy="9" r="2" fill="var(--rail)" /><circle cx="12" cy="15" r="2" fill="var(--rail)" /><circle cx="18" cy="7" r="2" fill="var(--rail)" /></svg>
);
export const Video = (p: SVGProps<SVGSVGElement>) => (
  <svg {...base(p)}><rect x="3" y="6" width="13" height="12" rx="2" /><path d="m16 10 5-3v10l-5-3" /></svg>
);
export const Gear = (p: SVGProps<SVGSVGElement>) => (
  <svg {...base(p)}><circle cx="12" cy="12" r="3" /><path d="M12 2v3M12 19v3M4.9 4.9 7 7M17 17l2.1 2.1M2 12h3M19 12h3M4.9 19.1 7 17M17 7l2.1-2.1" /></svg>
);
export const Chevron = (p: SVGProps<SVGSVGElement>) => (
  <svg {...base({ width: 16, height: 16, ...p })}><path d="m9 6 6 6-6 6" /></svg>
);
export const Minimize = (p: SVGProps<SVGSVGElement>) => (
  <svg {...base({ width: 14, height: 14, strokeWidth: 1.4, ...p })}><path d="M5 12h14" /></svg>
);
export const Maximize = (p: SVGProps<SVGSVGElement>) => (
  <svg {...base({ width: 14, height: 14, strokeWidth: 1.4, ...p })}><rect x="5" y="5" width="14" height="14" rx="1.5" /></svg>
);
export const Close = (p: SVGProps<SVGSVGElement>) => (
  <svg {...base({ width: 14, height: 14, strokeWidth: 1.4, ...p })}><path d="M6 6l12 12M18 6 6 18" /></svg>
);
export const Logo = (p: SVGProps<SVGSVGElement>) => (
  <svg {...base({ width: 14, height: 14, strokeWidth: 2.6, ...p })}><path d="M4 14v-2a8 8 0 0 1 16 0v2" /><path d="M4 14h3v6H4zM17 14h3v6h-3z" /></svg>
);
