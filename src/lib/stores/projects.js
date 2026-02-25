import { writable } from "svelte/store";

export const projects = writable([]);
export const tasks = writable([]);
export const selectedProject = writable(null);
