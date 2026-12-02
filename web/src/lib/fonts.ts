import localFont from "next/font/local";

export const inter = localFont({
  src: "../fonts/InterVariable-latin.woff2",
  variable: "--font-inter",
  weight: "100 900",
  display: "swap",
});

export const display = localFont({
  src: "../fonts/PlusJakartaSans-latin.woff2",
  variable: "--font-pjs",
  weight: "200 800",
  display: "swap",
});

export const mono = localFont({
  src: "../fonts/JetBrainsMonoNL-latin.woff2",
  variable: "--font-jbm",
  weight: "400",
  display: "swap",
  preload: false,
});
