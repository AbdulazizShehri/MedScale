// Re-export Icons + clean Download glyph for DownloadCenter
export { ArrowRight, ArrowUpRight, Check, ChevronDown, Close, CopyIcon, Doc, GitHub, GlobeIcon, Lock, Menu, Monitor, MoonIcon, PlatformIcon, Plus, SearchIcon, SunIcon, Terminal } from "./Icons";

export function Download({ size = 16 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d="M12 4v11m0 0-4.5-4.5M12 15l4.5-4.5M4 19h16" />
    </svg>
  );
}
