//! "Spot the RN Bug" Gotcha Drills (persisted in SQLite) and searchable Web-to-RN Cheatsheet.

use topcoat::{Result, context::Cx};

use crate::db::db;

#[derive(Debug, Clone, toasty::Model)]
pub struct GotchaDrill {
    #[key]
    #[auto]
    pub id: u64,

    pub slug: String,
    pub sort_order: u32,
    pub category: String,
    pub title: String,
    pub buggy_code: String,
    pub option_a: String,
    pub option_b: String,
    pub option_c: String,
    pub option_d: String,
    /// "A" | "B" | "C" | "D"
    pub correct_option: String,
    pub explanation: String,
    pub fixed_code: String,
    pub attempts: u32,
    pub missed: u32,
    pub solved: bool,
}

#[derive(Debug, Clone)]
pub struct DrillStats {
    pub total: usize,
    pub solved: usize,
    pub total_attempts: u32,
    pub total_missed: u32,
}

impl GotchaDrill {
    pub async fn list_all(cx: &Cx) -> Result<Vec<Self>> {
        let mut items = Self::all()
            .order_by(Self::fields().sort_order().asc())
            .exec(&mut db(cx))
            .await?;
        items.sort_by_key(|d| (d.sort_order, d.id));
        Ok(items)
    }

    pub fn stats(items: &[Self]) -> DrillStats {
        DrillStats {
            total: items.len(),
            solved: items.iter().filter(|d| d.solved).count(),
            total_attempts: items.iter().map(|d| d.attempts).sum(),
            total_missed: items.iter().map(|d| d.missed).sum(),
        }
    }

    /// Submits an answer ("A".."D"), persists attempts/missed/solved to SQLite, and returns true if correct.
    pub async fn submit_answer(cx: &Cx, id: u64, choice: &str) -> Result<bool> {
        let mut conn = db(cx);
        let mut drill = Self::get_by_id(&mut conn, &id).await?;
        let is_correct = drill.correct_option.eq_ignore_ascii_case(choice.trim());
        let attempts = drill.attempts.saturating_add(1);
        let missed = if is_correct {
            drill.missed
        } else {
            drill.missed.saturating_add(1)
        };
        let solved = drill.solved || is_correct;
        drill
            .update()
            .attempts(attempts)
            .missed(missed)
            .solved(solved)
            .exec(&mut conn)
            .await?;
        Ok(is_correct)
    }

    pub async fn reset_all(cx: &Cx) -> Result<()> {
        let items = Self::list_all(cx).await?;
        let mut conn = db(cx);
        for item in items {
            let mut row = Self::get_by_id(&mut conn, &item.id).await?;
            row.update()
                .attempts(0)
                .missed(0)
                .solved(false)
                .exec(&mut conn)
                .await?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CheatsheetEntry {
    pub category: &'static str,
    pub web: &'static str,
    pub rn: &'static str,
    pub note: &'static str,
}

pub const CHEATSHEET: &[CheatsheetEntry] = &[
    // Core Primitives
    CheatsheetEntry {
        category: "Core UI",
        web: "<div> / <section> / <main>",
        rn: "<View>",
        note: "Always display: flex with flexDirection: 'column' by default.",
    },
    CheatsheetEntry {
        category: "Core UI",
        web: "<p> / <span> / <h1>",
        rn: "<Text>",
        note: "ALL strings must be wrapped in <Text>. Raw text inside <View> crashes!",
    },
    CheatsheetEntry {
        category: "Core UI",
        web: "<button onClick={...}>",
        rn: "<Pressable onPress={...}>",
        note: "Prefer Pressable over TouchableOpacity; supports pressed state callback.",
    },
    CheatsheetEntry {
        category: "Core UI",
        web: "<input value={} onChange={e => ...}>",
        rn: "<TextInput value={} onChangeText={text => ...}>",
        note: "onChangeText passes the string directly — no e.target.value.",
    },
    CheatsheetEntry {
        category: "Core UI",
        web: "<img src=\"...\" />",
        rn: "<Image source={{ uri }} /> (or expo-image)",
        note: "Remote images require explicit width & height or they render 0x0!",
    },
    CheatsheetEntry {
        category: "Core UI",
        web: "overflow-y: auto",
        rn: "<ScrollView> / <FlatList> / <FlashList>",
        note: "Views never scroll automatically. Use FlatList/FlashList for >20 items.",
    },
    // Styling & NativeWind
    CheatsheetEntry {
        category: "Styling",
        web: "flexDirection default: row",
        rn: "flexDirection default: column",
        note: "The #1 mental shift! In RN, children stack vertically unless flex-row is set.",
    },
    CheatsheetEntry {
        category: "Styling",
        web: "height: 100vh / min-h-screen",
        rn: "flex: 1 (className=\"flex-1\")",
        note: "No vh/vw/rem units in RN StyleSheet. Use flex-1 or useWindowDimensions().",
    },
    CheatsheetEntry {
        category: "Styling",
        web: "CSS cascade (color on parent div)",
        rn: "No style inheritance from <View> to <Text>",
        note: "Text color & fontSize MUST live on <Text> (nested <Text> does inherit).",
    },
    CheatsheetEntry {
        category: "Styling",
        web: "border: 1px solid #333",
        rn: "borderWidth: 1, borderColor: '#333'",
        note: "No CSS shorthand for border/margin/padding in StyleSheet (NativeWind handles classes).",
    },
    CheatsheetEntry {
        category: "Styling",
        web: "box-shadow: 0 4px 12px rgba(...)",
        rn: "iOS shadow* props + Android elevation (or boxShadow in RN 0.76+)",
        note: "Always test shadows on both iOS and Android; elevation clips differently.",
    },
    CheatsheetEntry {
        category: "Styling",
        web: "position: fixed",
        rn: "position: 'absolute' inside root flex-1 container",
        note: "No viewport-fixed positioning; anchor overlays inside the root layout.",
    },
    CheatsheetEntry {
        category: "Styling",
        web: "Tailwind hover: / cursor-pointer",
        rn: "NativeWind active: / Pressable ({ pressed })",
        note: "Mobile has touch press states, not mouse hover.",
    },
    // Navigation
    CheatsheetEntry {
        category: "Navigation",
        web: "Next.js App Router (app/page.tsx)",
        rn: "Expo Router (app/index.tsx, _layout.tsx)",
        note: "File-based routing! Stack, Tabs, and Modal groups via (tabs) & _layout.tsx.",
    },
    CheatsheetEntry {
        category: "Navigation",
        web: "<Link href=\"/posts/42\">",
        rn: "<Link href=\"/posts/42\" asChild> or router.push('/posts/42')",
        note: "Use asChild when wrapping a custom <Pressable>.",
    },
    CheatsheetEntry {
        category: "Navigation",
        web: "useParams() / useSearchParams()",
        rn: "useLocalSearchParams<{ id: string }>()",
        note: "Typed dynamic params straight from expo-router.",
    },
    CheatsheetEntry {
        category: "Navigation",
        web: "Browser back button / History stack",
        rn: "Native Stack keeps previous screens mounted in memory!",
        note: "useEffect mount runs once; use useFocusEffect for screen re-entry.",
    },
    // Storage & State
    CheatsheetEntry {
        category: "Storage & Data",
        web: "localStorage.getItem('k')",
        rn: "AsyncStorage (async) or react-native-mmkv (sync)",
        note: "Never store auth tokens in AsyncStorage — use expo-secure-store!",
    },
    CheatsheetEntry {
        category: "Storage & Data",
        web: "HTTP-only Auth Cookies",
        rn: "Firebase Auth + AsyncStorage persistence / SecureStore tokens",
        note: "Initialize Firebase Auth with getReactNativePersistence(AsyncStorage).",
    },
    CheatsheetEntry {
        category: "Storage & Data",
        web: "navigator.onLine",
        rn: "@react-native-community/netinfo",
        note: "Pair with TanStack Query onlineManager or Firestore offline persistence.",
    },
    // Native & Layout Safety
    CheatsheetEntry {
        category: "Native APIs",
        web: "No notch / keyboard overlap",
        rn: "react-native-safe-area-context + KeyboardAvoidingView",
        note: "Always use SafeAreaView from react-native-safe-area-context (not core RN).",
    },
    CheatsheetEntry {
        category: "Native APIs",
        web: "<input type=\"file\" accept=\"image/*\">",
        rn: "expo-image-picker / expo-camera",
        note: "Handle denied permissions gracefully with a Linking.openSettings() prompt.",
    },
    CheatsheetEntry {
        category: "Native APIs",
        web: "navigator.geolocation",
        rn: "expo-location",
        note: "Request foreground permissions; always handle emulator null locations.",
    },
    CheatsheetEntry {
        category: "Native APIs",
        web: "Web Push / Service Worker",
        rn: "expo-notifications + Expo Push Service (100% Free!)",
        note: "Works with Firebase Spark Plan without Cloud Functions!",
    },
    CheatsheetEntry {
        category: "Native APIs",
        web: "CSS transitions / Framer Motion",
        rn: "react-native-reanimated (UI thread 60/120fps) + Gesture Handler",
        note: "Worklets run on the native UI thread without blocking JS.",
    },
    // Build & Release
    CheatsheetEntry {
        category: "Build & Release",
        web: "vercel deploy / next build",
        rn: "eas build --platform android --profile preview (APK)",
        note: "EAS Free Tier gives free cloud builds so you can ship installable APKs!",
    },
    CheatsheetEntry {
        category: "Build & Release",
        web: ".env.local (NEXT_PUBLIC_*)",
        rn: ".env (EXPO_PUBLIC_*) + EAS Secrets",
        note: "Only EXPO_PUBLIC_* vars are inlined into the JS bundle; never commit secrets.",
    },
    CheatsheetEntry {
        category: "Build & Release",
        web: "Chrome DevTools Network/Elements",
        rn: "Expo DevTools (press 'j'), React DevTools, npx expo-doctor",
        note: "Development Builds (expo-dev-client) unlock native modules beyond Expo Go.",
    },
];
