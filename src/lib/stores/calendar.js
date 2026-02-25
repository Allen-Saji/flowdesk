import { writable } from "svelte/store";

export const events = writable([]);
export const calendarView = writable("month");
export const currentDate = writable(new Date());
