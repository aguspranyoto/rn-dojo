CREATE TABLE "portfolio_projects" (
    "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    "slug" TEXT NOT NULL,
    "sort_order" INTEGER NOT NULL,
    "title" TEXT NOT NULL,
    "tagline" TEXT NOT NULL,
    "tier" TEXT NOT NULL,
    "status" TEXT NOT NULL,
    "problem_statement" TEXT NOT NULL,
    "firebase_architecture" TEXT NOT NULL,
    "native_features" TEXT NOT NULL,
    "github_url" TEXT NOT NULL,
    "apk_url" TEXT NOT NULL,
    "notes" TEXT NOT NULL
);
-- #[toasty::breakpoint]
CREATE TABLE "flex_presets" (
    "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    "name" TEXT NOT NULL,
    "flex_direction" TEXT NOT NULL,
    "justify_content" TEXT NOT NULL,
    "align_items" TEXT NOT NULL,
    "gap" INTEGER NOT NULL,
    "padding" INTEGER NOT NULL,
    "safe_area" BOOLEAN NOT NULL,
    "item_count" INTEGER NOT NULL,
    "item_flex_one" BOOLEAN NOT NULL
);
-- #[toasty::breakpoint]
CREATE TABLE "gotcha_drills" (
    "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    "slug" TEXT NOT NULL,
    "sort_order" INTEGER NOT NULL,
    "category" TEXT NOT NULL,
    "title" TEXT NOT NULL,
    "buggy_code" TEXT NOT NULL,
    "option_a" TEXT NOT NULL,
    "option_b" TEXT NOT NULL,
    "option_c" TEXT NOT NULL,
    "option_d" TEXT NOT NULL,
    "correct_option" TEXT NOT NULL,
    "explanation" TEXT NOT NULL,
    "fixed_code" TEXT NOT NULL,
    "attempts" INTEGER NOT NULL,
    "missed" INTEGER NOT NULL,
    "solved" BOOLEAN NOT NULL
);
-- #[toasty::breakpoint]
CREATE TABLE "roadmap_topics" (
    "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    "slug" TEXT NOT NULL,
    "week" INTEGER NOT NULL,
    "sort_order" INTEGER NOT NULL,
    "category" TEXT NOT NULL,
    "title" TEXT NOT NULL,
    "summary" TEXT NOT NULL,
    "status" TEXT NOT NULL,
    "est_minutes" INTEGER NOT NULL,
    "web_code" TEXT NOT NULL,
    "rn_code" TEXT NOT NULL,
    "gotchas" TEXT NOT NULL,
    "notes" TEXT NOT NULL
);
-- #[toasty::breakpoint]
CREATE TABLE "study_logs" (
    "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    "log_date" TEXT NOT NULL,
    "minutes" INTEGER NOT NULL,
    "focus_area" TEXT NOT NULL,
    "note" TEXT NOT NULL
);
-- #[toasty::breakpoint]
CREATE TABLE "project_milestones" (
    "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    "project_slug" TEXT NOT NULL,
    "sort_order" INTEGER NOT NULL,
    "category" TEXT NOT NULL,
    "title" TEXT NOT NULL,
    "detail" TEXT NOT NULL,
    "done" BOOLEAN NOT NULL
);
