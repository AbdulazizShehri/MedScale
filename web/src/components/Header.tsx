"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { useEffect, useRef, useState } from "react";
import { asset, github, languageSwitchHref, navAr, navEn, type NavGroup } from "@/lib/site";
import { ChevronDown, Close, Star, GlobeIcon, Menu } from "./Icons";
import styles from "./Header.module.css";

function isGroupActive(pathname: string, g: NavGroup): boolean {
  if (g.href === "/" || g.href === "/ar/") return pathname === g.href;
  if (pathname === g.href || pathname.startsWith(g.href)) return true;
  return Boolean(g.items?.some((item) => pathname === item.href || pathname.startsWith(item.href)));
}

export function Header({ locale = "en" }: { locale?: "en" | "ar" }) {
  const pathname = usePathname() || (locale === "ar" ? "/ar/" : "/");
  const isAr = locale === "ar";
  const groups = isAr ? navAr : navEn;
  const [openMenu, setOpenMenu] = useState<string | null>(null);
  const [mobileOpen, setMobileOpen] = useState(false);
  const headerRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    setOpenMenu(null);
    setMobileOpen(false);
  }, [pathname]);

  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      if (e.key === "Escape") {
        setOpenMenu(null);
        setMobileOpen(false);
      }
    }
    function onPointerDown(e: MouseEvent) {
      if (headerRef.current && !headerRef.current.contains(e.target as Node)) {
        setOpenMenu(null);
      }
    }
    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("mousedown", onPointerDown);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("mousedown", onPointerDown);
    };
  }, []);

  const switchHref = languageSwitchHref(pathname, isAr ? "en" : "ar");
  const starLabel = isAr ? "أضف نجمة على GitHub" : "Star on GitHub";
  const downloadHref = isAr ? "/ar/download/" : "/download/";
  const homeHref = isAr ? "/ar/" : "/";

  return (
    <header ref={headerRef} className={styles.siteHeader}>
      <div className={`shell ${styles.headerInner}`}>
        <Link className={styles.brandLink} href={homeHref} aria-label={isAr ? "الصفحة الرئيسية لميدسكيل" : "MedScale home"}>
          <img
            src={asset("/brand/medscale-horizontal-white.svg")}
            alt="MedScale"
            width={132}
            height={22}
          />
        </Link>

        <nav className={styles.nav} aria-label={isAr ? "التنقل الرئيسي" : "Main navigation"}>
          {groups.map((g) => {
            const isActive = isGroupActive(pathname, g);
            if (!g.items) {
              return (
                <Link
                  key={g.id}
                  href={g.href}
                  aria-current={pathname === g.href ? "page" : undefined}
                  className={`${styles.navLink} ${isActive ? styles.navLinkActive : ""}`}
                >
                  {g.label}
                </Link>
              );
            }
            const isOpen = openMenu === g.id;
            return (
              <div
                key={g.id}
                className={styles.navGroup}
                onBlur={(e) => {
                  if (isOpen && !e.currentTarget.contains(e.relatedTarget as Node | null)) {
                    setOpenMenu(null);
                  }
                }}
              >
                <button
                  type="button"
                  className={`${styles.navTrigger} ${isActive ? styles.navLinkActive : ""}`}
                  aria-expanded={isOpen}
                  aria-controls={`nav-menu-${g.id}`}
                  onClick={() => setOpenMenu(isOpen ? null : g.id)}
                >
                  <span>{g.label}</span>
                  <ChevronDown size={13} />
                </button>
                <div id={`nav-menu-${g.id}`} className={styles.dropdown} hidden={!isOpen}>
                  {g.items.map((item) => (
                    <Link
                      key={item.href}
                      href={item.href}
                      aria-current={pathname === item.href ? "page" : undefined}
                      className={styles.dropdownItem}
                      onClick={() => setOpenMenu(null)}
                    >
                      <strong>{item.label}</strong>
                      <span>{item.desc}</span>
                    </Link>
                  ))}
                </div>
              </div>
            );
          })}
        </nav>

        <div className={styles.utility}>
          <Link
            href={switchHref}
            prefetch={false}
            className={styles.langBtn}
            lang={isAr ? "en" : "ar"}
            aria-label={isAr ? "Switch to English" : "التبديل إلى العربية"}
          >
            <GlobeIcon size={14} />
            <span>{isAr ? "EN" : "العربية"}</span>
          </Link>

          <a
            href={github}
            target="_blank"
            rel="noopener noreferrer"
            className={`btn btn-secondary ${styles.ghBtn}`}
            aria-label={starLabel}
            title={starLabel}
          >
            <Star size={17} />
            <span>{starLabel}</span>
          </a>

          <Link href={downloadHref} className={`btn btn-primary ${styles.ctaBtn}`}>
            {isAr ? "تنزيل MedScale" : "Download MedScale"}
          </Link>

          <button
            type="button"
            className={styles.menuToggle}
            aria-expanded={mobileOpen}
            aria-controls="mobile-nav-drawer"
            aria-label={
              mobileOpen
                ? isAr
                  ? "إغلاق القائمة"
                  : "Close menu"
                : isAr
                  ? "فتح القائمة"
                  : "Open menu"
            }
            onClick={() => setMobileOpen((v) => !v)}
          >
            {mobileOpen ? <Close /> : <Menu />}
          </button>
        </div>
      </div>

      <div id="mobile-nav-drawer" className={styles.mobileMenu} hidden={!mobileOpen}>
        <div className={`shell ${styles.mobileList}`}>
          <Link href={downloadHref} className="btn btn-primary" onClick={() => setMobileOpen(false)}>
            {isAr ? "تنزيل MedScale" : "Download MedScale"}
          </Link>
          <a href={github} className="btn btn-secondary" target="_blank" rel="noopener noreferrer">
            <Star size={17} /> {starLabel}
          </a>
          {groups.map((g) => (
            <div key={g.id}>
              {g.items ? (
                <>
                  <div className={styles.mobileSectionLabel}>{g.label}</div>
                  {g.items.map((item) => (
                    <Link
                      key={item.href}
                      href={item.href}
                      className={styles.mobileLink}
                      onClick={() => setMobileOpen(false)}
                    >
                      <span>{item.label}</span>
                    </Link>
                  ))}
                </>
              ) : (
                <Link href={g.href} className={styles.mobileLink} onClick={() => setMobileOpen(false)}>
                  <span>{g.label}</span>
                </Link>
              )}
            </div>
          ))}
        </div>
      </div>
    </header>
  );
}
