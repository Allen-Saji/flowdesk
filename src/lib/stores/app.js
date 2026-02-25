import { writable } from "svelte/store";

export const currentPage = writable("dashboard");
export const isLocked = writable(true);
export const hasPin = writable(false);
export const theme = writable(localStorage.getItem("theme") || "light");

theme.subscribe((value) => {
  if (typeof document !== "undefined") {
    document.documentElement.setAttribute("data-theme", value);
    localStorage.setItem("theme", value);
  }
});
