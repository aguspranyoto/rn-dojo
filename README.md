# RN Dojo

A local-only training ground and portfolio command center built in Rust (**Topcoat + Toasty + SQLite**) with one concrete goal: **take a 3-year Web Frontend Developer (React, Next.js, TypeScript, Tailwind) to production-ready React Native (Expo + TypeScript) engineer — and ship 3 real, installable portfolio apps on a 100% free stack.**

No auth wall, no Docker, no cloud database, no subscription. Every note, checklist tick, study session, Flexbox preset, and missed quiz attempt lives locally in `data.db`.

---

## The Goal: `0/3` -> `3/3` Production Apps Shipped

You already know React hooks, TypeScript, Next.js App Router, and Tailwind CSS. You don't need another beginner tutorial explaining `useState` — you need to rewire web muscle memory (`div` -> `View`, `flex-row` -> `flex-col`, `localStorage` -> `SecureStore`, `100vh` -> `flex-1` + `SafeAreaView`, `useEffect` -> `useFocusEffect`) and prove mobile competence with **3 shipped, recruiter-verifiable APKs**.

RN Dojo structures that transition into a **4–6 week sprint** gated by **3 progressive portfolio apps** engineered to run **100% free on the Firebase Spark Plan** (zero Blaze upgrades, zero paid Cloud Functions or Firebase Storage):

| App | Tier | What It Proves | 100% Free Stack Strategy |
| :--- | :--- | :--- | :--- |
| **1. SplitSnap** | Foundation (Weeks 2–3) | Expo Router tabs/modals, Camera & gallery receipt capture, on-device compression, Native Share Sheet, haptics | Firebase Auth + Firestore real-time ledgers + `expo-image-manipulator` (`<40KB` base64 thumbnails or free Cloudinary unsigned uploads) + strict `firestore.rules` |
| **2. TrailPulse** | Native & Offline (Weeks 4–5) | Foreground GPS tracking (`expo-location`), interactive dark maps, QR checkpoint scanner (`expo-camera`), NetInfo offline sync queue | Firestore `persistentLocalCache()` + batched single-doc polyline writes (stays well under Spark's 20K writes/day) + free OpenStreetMap `<UrlTile>` layers |
| **3. ShiftSync** | Production Capstone (Weeks 5–6) | Push notifications + deep linking (`/shifts/[id]`), Biometric lock (`expo-local-authentication` + `expo-secure-store`), 60fps Reanimated swipe gestures, RBAC | Role-based `firestore.rules` (`manager` vs `staff`) + free **Expo Push API** triggered without paid Cloud Functions + signed EAS Android Preview APK |

---

## Features

- **Command Center Dashboard (`/`)**
  - **Portfolio Graduation Gate (`X/3 Production Apps Shipped`)** with live readiness progress bars for SplitSnap, TrailPulse, and ShiftSync.
  - Overall roadmap completion and Gotcha Drill mastery metrics.
  - **Quick Jump** cards that automatically surface your next unfinished roadmap topic and next unchecked portfolio milestone.
  - **Study Streak & Study-Time Logger** with quick Pomodoro / deep-work presets (`25m`, `45m`, `90m`) and SQLite-backed session history.

- **4–6 Week Web-to-RN Roadmap (`/roadmap` & `/roadmap/{id}`)**
  - 18 hands-on topics spanning Weeks 1–6: Expo SDK & Dev Builds, Core Primitives, Flexbox/NativeWind v4, SafeArea & KeyboardAvoidingView, FlatList virtualization, Expo Router, Auth hydration, SecureStore/MMKV, Firebase Spark offline patterns, Camera/QR, GPS/Maps, Free Expo Push, Reanimated, Firestore Rules, and EAS APK builds.
  - Filter by status (`todo` / `in_progress` / `done`), week (`W1`–`W6`), or live search.
  - Dedicated topic detail view with **side-by-side Web React vs. React Native code**, key web-dev gotchas, and **editable personal study notes** persisted to SQLite.

- **3 Portfolio Projects Tracker (`/portfolio` & `/portfolio/{id}`)**
  - Problem statement, free-tier Firebase Spark architecture blueprint, and required native API breakdown for each app.
  - Trackable 8-item **Production-Readiness Checklist** per app (strict `firestore.rules`, offline/loading/empty/error states, `strict: true` TS + Zod validation, permission-denied fallbacks, EAS Android `.apk` build, demo video & README).
  - Persistent **GitHub repo URL**, **EAS APK link**, and **personal architecture/build devlog notes**.

- **Interactive Mobile Flexbox Playground (`/playground`)**
  - Client-side reactive iOS-style phone frame to experiment with `flexDirection`, `justifyContent`, `alignItems`, `gap`, `padding`, child count, and `flex: 1`.
  - Visual **`SafeAreaView` toggle** showing how content collides with the Dynamic Island and bottom home indicator when insets are omitted.
  - Live switchable **NativeWind** and **RN `StyleSheet`** code output, plus **saveable presets** stored in SQLite.

- **Web-Dev Gotcha Drills & Cheatsheet (`/drills`)**
  - **10 "Spot the RN Bug" Drills** covering the exact traps that hit React web devs (bare `0` crash inside `<View>`, missing text cascade, 0x0 remote `<Image>`, nested `FlatList` inside `ScrollView`, `onChange` vs `onChangeText`, core `SafeAreaView` on Android, mounted stack `useEffect`, etc.) — tracks attempts, **missed attempts**, and solved state in SQLite.
  - **Searchable Web-to-RN Cheatsheet** (28 mappings across Core UI, Styling, Navigation, Storage, Native APIs, and EAS Build/Release).

---

## Tech Stack

- **Framework:** [Topcoat](https://github.com/tokio-rs/topcoat) (`v0.12.1`) — server-rendered async Rust views with reactive browser signals, shards, and RPC procedures (no client WASM).
- **Database:** [Toasty](https://github.com/tokio-rs/toasty) (`v0.11`) + **SQLite** (`data.db`) with idempotent first-run auto-seeding.
- **Styling:** Topcoat UI + Tailwind CSS (dark-mode obsidian & cyan theme) + Lucide icons + Geist font.

---

## Running Locally

### Prerequisites
- Rust toolchain (`cargo` / `rustc`)
- Topcoat CLI (`cargo install topcoat-cli`)

### First-Time Database Setup (if `data.db` isn't created yet)
```sh
cargo run -- toasty migration apply
```
*(Migrations are already generated under `toasty/`. On startup, RN Dojo idempotently seeds all roadmap topics, portfolio projects, milestones, Flexbox presets, and gotcha drills into `data.db`.)*

### Start the App
For development with live rebuild/reload:
```sh
topcoat dev
```
Or run directly (after `topcoat asset bundle`):
```sh
cargo run
```
Open **<http://127.0.0.1:3000>** in your browser. Override the bind address anytime with `HOST` and `PORT`.

---

## Project Layout

```text
src/
├── main.rs                 # SQLite connect, Toasty CLI hook, idempotent auto-seed, server start
├── db.rs                   # Toasty SQLite connection (`sqlite:data.db`)
├── app.rs                  # Root dark-mode shell layout, Dashboard, Study Logger shard/procedures
├── app/
│   ├── roadmap.rs          # Filterable 4–6 week roadmap checklist
│   ├── roadmap/topic_id.rs # Side-by-side Web vs RN detail guide & personal notes
│   ├── portfolio.rs        # 3 Portfolio Apps graduation gate & free-tier guardrails
│   ├── portfolio/project_id.rs # Architecture blueprint, readiness checklist & saved links
│   ├── playground.rs       # Reactive phone-frame Flexbox lab & SQLite presets
│   └── drills.rs           # "Spot the RN Bug" quiz & searchable Web-to-RN cheatsheet
├── features/
│   ├── roadmap.rs          # RoadmapTopic model & queries
│   ├── portfolio.rs        # PortfolioProject & ProjectMilestone models
│   ├── study.rs            # StudyLog model & streak calculation
│   ├── playground.rs       # FlexPreset model
│   ├── drills.rs           # GotchaDrill model & static Web-to-RN cheatsheet entries
│   └── seed.rs             # Idempotent first-run database seeder
└── components/             # Topcoat UI primitives (badge, button, card, input, textarea)
```
