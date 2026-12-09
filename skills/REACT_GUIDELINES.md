# React & TypeScript Guidelines (`REACT_GUIDELINES.md`)

- **Strict TypeScript:** `strict: true`, no `any` escapes, typed Tauri command wrappers and event payloads in `src/lib/tauri.ts`.
- **Component Design:** Functional components, small single-purpose hooks, explicit loading/empty/error states.
- **UI/UX:** Clean, GNOME-friendly, Tailwind CSS, support light and dark themes (`prefers-color-scheme` + user override), keyboard-first navigation, accessible ARIA labels.
- **Floating Recording Widget:** Keep bundle/render weight minimal; subscribe only to `app-state-changed` and `audio-level` events.

