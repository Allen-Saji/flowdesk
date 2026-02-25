import { writable } from "svelte/store";

export const timeEntries = writable([]);
export const activeTimer = writable(null);
export const elapsed = writable(0);
