//! Idempotent SQLite auto-seeder for RN Dojo.
//! Runs on server startup (never duplicates records across restarts).

use std::collections::HashSet;

use toasty::Db;

use crate::features::{
    drills::GotchaDrill,
    playground::FlexPreset,
    portfolio::{PortfolioProject, ProjectMilestone},
    roadmap::RoadmapTopic,
};

pub async fn ensure_seeded(db: &Db) -> toasty::Result<()> {
    let mut conn = db.clone();
    seed_roadmap(&mut conn).await?;
    seed_portfolio(&mut conn).await?;
    seed_flex_presets(&mut conn).await?;
    seed_gotcha_drills(&mut conn).await?;
    Ok(())
}

async fn seed_roadmap(db: &mut Db) -> toasty::Result<()> {
    let existing: HashSet<String> = RoadmapTopic::all()
        .exec(db)
        .await?
        .into_iter()
        .map(|t| t.slug)
        .collect();

    struct SeedTopic {
        slug: &'static str,
        week: u32,
        sort_order: u32,
        category: &'static str,
        title: &'static str,
        summary: &'static str,
        est_minutes: u32,
        web_code: &'static str,
        rn_code: &'static str,
        gotchas: &'static str,
    }

    let topics = [
        // WEEK 1: Expo, Tooling & Core Mental Shift
        SeedTopic {
            slug: "w1-expo-dev-client",
            week: 1,
            sort_order: 1,
            category: "Expo & Tooling",
            title: "Expo SDK, TypeScript Strict & Dev Builds vs Expo Go",
            summary: "Set up an Expo + TypeScript workspace, understand Metro bundler vs Vite/Next.js, and know when to graduate from Expo Go to a custom Development Build.",
            est_minutes: 45,
            web_code: r#"// Web: Next.js / Vite
npx create-next-app@latest my-app --ts --tailwind
// Runs in Chrome with DOM + Web APIs
// Env vars: NEXT_PUBLIC_API_URL"#,
            rn_code: r#"// React Native: Expo + TypeScript
npx create-expo-app@latest my-app --template tabs
npx expo install expo-dev-client
// Metro bundles JS for Hermes engine on iOS/Android
// Env vars: process.env.EXPO_PUBLIC_FIREBASE_API_KEY"#,
            gotchas: "Expo Go cannot run arbitrary custom native modules (like react-native-mmkv or custom Firebase native SDKs) — use `npx expo prebuild` / EAS Dev Builds.\nNever use `npm install` blindly for Expo packages; run `npx expo install <pkg>` to lock compatible native versions.\nHermes is the JS engine (not V8); some Node/DOM globals like `window` or `document` do not exist.",
        },
        SeedTopic {
            slug: "w1-core-primitives",
            week: 1,
            sort_order: 2,
            category: "Core UI & Layout",
            title: "Core UI Primitives: View, Text, Pressable, Image",
            summary: "Translate your HTML muscle memory (`div`, `p`, `button`, `img`) to React Native's native view hierarchy.",
            est_minutes: 45,
            web_code: r#"export function ProfileCard({ name, avatar, onFollow }: Props) {
  return (
    <div className="flex items-center gap-3 p-4 rounded-xl bg-zinc-900">
      <img src={avatar} className="w-12 h-12 rounded-full" />
      <p className="text-white font-semibold">{name}</p>
      <button onClick={onFollow} className="ml-auto px-3 py-1 bg-cyan-500">
        Follow
      </button>
    </div>
  );
}"#,
            rn_code: r#"import { View, Text, Image, Pressable } from 'react-native';

export function ProfileCard({ name, avatar, onFollow }: Props) {
  return (
    <View className="flex-row items-center gap-3 p-4 rounded-xl bg-zinc-900">
      <Image source={{ uri: avatar }} className="w-12 h-12 rounded-full" />
      <Text className="text-white font-semibold">{name}</Text>
      <Pressable onPress={onFollow} className="ml-auto px-3 py-1.5 rounded-lg bg-cyan-500 active:opacity-80">
        <Text className="text-zinc-950 font-medium">Follow</Text>
      </Pressable>
    </View>
  );
}"#,
            gotchas: "Every visible string MUST be inside `<Text>`. Putting raw text or `{count && <Text>...}` (when count is 0!) inside `<View>` throws a fatal red-screen crash.\nRemote `<Image source={{ uri }} />` renders 0x0 unless explicit width & height are supplied.\nUse `<Pressable>` instead of `<Button>` (ugly OS default) or legacy `<TouchableOpacity>`.",
        },
        SeedTopic {
            slug: "w1-flexbox-nativewind",
            week: 1,
            sort_order: 3,
            category: "Core UI & Layout",
            title: "Mobile Flexbox (Column Default) & NativeWind v4",
            summary: "Master React Native's Yoga layout engine, why `flexDirection` defaults to `column`, and how Tailwind translates via NativeWind v4.",
            est_minutes: 60,
            web_code: r#"// Web CSS: flex defaults to ROW, text inherits color
<div className="min-h-screen flex flex-col justify-between text-white">
  <header className="flex items-center justify-between p-4">
    <h1>Dashboard</h1>
    <span>v1.0</span>
  </header>
</div>"#,
            rn_code: r#"// RN + NativeWind: View is ALWAYS flex-col, no CSS cascade to Text!
<View className="flex-1 justify-between bg-zinc-950">
  <View className="flex-row items-center justify-between p-4">
    <Text className="text-white text-xl font-bold">Dashboard</Text>
    <Text className="text-zinc-400 text-xs">v1.0</Text>
  </View>
</View>"#,
            gotchas: "Default `flexDirection` is `column`, NOT `row` — always add `flex-row` for horizontal rows.\nNo CSS cascade from `<View>` to `<Text>`: putting `text-white` on a `<View>` does NOTHING.\nNo `100vh`, `rem`, or `px` units in StyleSheet; use `flex: 1` (`flex-1`) and density-independent numbers.",
        },

        // WEEK 2: Mobile Ergonomics, Lists & Forms
        SeedTopic {
            slug: "w2-safe-area-keyboard",
            week: 2,
            sort_order: 4,
            category: "Core UI & Layout",
            title: "SafeAreaView, StatusBar & KeyboardAvoidingView",
            summary: "Prevent notches, Dynamic Islands, gesture bars, and soft keyboards from covering your inputs and CTAs.",
            est_minutes: 45,
            web_code: r#"// Web: browser chrome handles viewport insets automatically
<main className="h-screen flex flex-col">
  <div className="flex-1 overflow-y-auto">{messages}</div>
  <form className="p-3 border-t">
    <input placeholder="Write a reply..." />
  </form>
</main>"#,
            rn_code: r#"import { KeyboardAvoidingView, Platform, ScrollView, TextInput } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';

export function ChatScreen() {
  return (
    <SafeAreaView className="flex-1 bg-zinc-950" edges={['top', 'bottom']}>
      <KeyboardAvoidingView
        className="flex-1"
        behavior={Platform.OS === 'ios' ? 'padding' : 'height'}
      >
        <ScrollView keyboardShouldPersistTaps="handled" className="flex-1" />
        <TextInput placeholder="Write a reply..." className="p-3 text-white border-t border-zinc-800" />
      </KeyboardAvoidingView>
    </SafeAreaView>
  );
}"#,
            gotchas: "Always import `SafeAreaView` from `react-native-safe-area-context`, NOT from `react-native` (core SafeAreaView ignores Android!).\nSet `keyboardShouldPersistTaps=\"handled\"` on ScrollViews containing forms so tapping Submit doesn't just dismiss the keyboard.\nTest `KeyboardAvoidingView` on BOTH iOS (`padding`) and Android (`height` or `android:windowSoftInputMode`).",
        },
        SeedTopic {
            slug: "w2-flatlist-virtualization",
            week: 2,
            sort_order: 5,
            category: "Core UI & Layout",
            title: "High-FPS Lists: ScrollView vs FlatList & FlashList",
            summary: "Avoid memory spikes and janky scrolling by virtualizing feeds with `FlatList` and pull-to-refresh.",
            est_minutes: 50,
            web_code: r#"// Web: .map() inside an overflow container
<div className="overflow-y-auto space-y-2">
  {expenses.map((item) => (
    <ExpenseRow key={item.id} item={item} />
  ))}
</div>"#,
            rn_code: r#"import { FlatList, RefreshControl } from 'react-native';

<FlatList
  data={expenses}
  keyExtractor={(item) => item.id}
  renderItem={({ item }) => <ExpenseRow item={item} />}
  contentContainerClassName="p-4 gap-3"
  ListEmptyComponent={<EmptyState />}
  refreshControl={<RefreshControl refreshing={isRefetching} onRefresh={refetch} />}
/>"#,
            gotchas: "Never wrap a `FlatList` inside a vertical `ScrollView` — it disables virtualization and throws a warning.\nUse `contentContainerStyle` / `contentContainerClassName` for inner padding & `gap` inside scrollable lists, NOT `style`.\nAlways provide `keyExtractor` returning a stable string ID, and memoize row components for 60/120fps scrolling.",
        },
        SeedTopic {
            slug: "w2-forms-textinput",
            week: 2,
            sort_order: 6,
            category: "Core UI & Layout",
            title: "TextInput, React Hook Form & Zod on Mobile",
            summary: "Build rock-solid mobile forms with proper keyboard types, return-key chaining, and Zod validation.",
            est_minutes: 45,
            web_code: r#"<form onSubmit={handleSubmit(onSubmit)}>
  <input
    type="email"
    value={email}
    onChange={(e) => setEmail(e.target.value)}
  />
  <button type="submit">Continue</button>
</form>"#,
            rn_code: r##"<TextInput
  value={email}
  onChangeText={setEmail}
  keyboardType="email-address"
  autoCapitalize="none"
  autoCorrect={false}
  returnKeyType="next"
  onSubmitEditing={() => passwordRef.current?.focus()}
  placeholder="dev@rn-dojo.app"
  placeholderTextColor="#71717a"
  className="h-11 rounded-lg border border-zinc-700 px-3 text-white"
/>"##,
            gotchas: "There is NO `<form>` element or native submit event in RN — wire `onPress` on your CTA button and `onSubmitEditing` on the last `TextInput`.\n`onChangeText` gives the raw `string`, not a DOM event.\nAlways set `autoCapitalize=\"none\"` on email/username inputs or iOS will capitalize the first letter!",
        },

        // WEEK 3: Navigation (Expo Router)
        SeedTopic {
            slug: "w3-expo-router-basics",
            week: 3,
            sort_order: 7,
            category: "Navigation",
            title: "Expo Router: Next.js App Router for Mobile",
            summary: "Leverage your Next.js App Router experience to build native Stack, Bottom Tabs, and Modal routes with typed file paths.",
            est_minutes: 55,
            web_code: r#"// Next.js App Router
// app/layout.tsx
// app/page.tsx
// app/projects/[id]/page.tsx
import Link from 'next/link';
<Link href={`/projects/${id}`}>Open</Link>"#,
            rn_code: r#"// Expo Router
// app/_layout.tsx        -> <Stack />
// app/(tabs)/_layout.tsx -> <Tabs />
// app/(tabs)/index.tsx
// app/projects/[id].tsx
import { Link, router } from 'expo-router';
<Link href={{ pathname: '/projects/[id]', params: { id } }} asChild>
  <Pressable><Text>Open</Text></Pressable>
</Link>"#,
            gotchas: "When wrapping a custom `<Pressable>` in `<Link>`, pass `asChild` so the Pressable receives navigation events cleanly.\nRoute groups like `(tabs)` or `(auth)` organize layouts without adding URL segments — identical to Next.js!\nUnlike web pages, pushed Native Stack screens STAY MOUNTED behind the active screen.",
        },
        SeedTopic {
            slug: "w3-focus-lifecycle-deeplinks",
            week: 3,
            sort_order: 8,
            category: "Navigation",
            title: "Screen Focus Lifecycle, Modals & Deep Linking",
            summary: "Handle `useFocusEffect`, native modal presentations, and opening specific screens directly from push notifications or URLs.",
            est_minutes: 45,
            web_code: r#"// Web: navigating back remounts page or fires popstate
useEffect(() => {
  fetchLatestData();
}, []);"#,
            rn_code: r#"import { useFocusEffect } from 'expo-router';
import { useCallback } from 'react';

useFocusEffect(
  useCallback(() => {
    refreshShiftBoard();
    return () => { /* screen blurred */ };
  }, [])
);
// app.json -> "scheme": "shiftsync"
// Deep link: shiftsync://shifts/42 opens app/shifts/[id].tsx!"#,
            gotchas: "`useEffect(..., [])` does NOT re-run when the user swipes back to a screen already on the stack — use `useFocusEffect`.\nAlways wrap the callback passed to `useFocusEffect` in `useCallback` to avoid infinite loops.\nTest deep links locally with `npx uri-scheme open myapp://shifts/42 --android`.",
        },
        SeedTopic {
            slug: "w3-auth-route-guards",
            week: 3,
            sort_order: 9,
            category: "Navigation",
            title: "Auth Guards & Splash Screen Hydration",
            summary: "Prevent login flicker by holding `SplashScreen.preventAutoHideAsync()` until Firebase Auth restores persisted state.",
            est_minutes: 40,
            web_code: r#"// Next.js: middleware.ts checks HTTP-only cookie before render
export function middleware(req: NextRequest) {
  if (!req.cookies.get('session')) return NextResponse.redirect('/login');
}"#,
            rn_code: r#"import { Redirect, Stack } from 'expo-router';
import * as SplashScreen from 'expo-splash-screen';

SplashScreen.preventAutoHideAsync();
// Once onAuthStateChanged resolves:
// SplashScreen.hideAsync();
// In (app)/_layout.tsx:
if (!user) return <Redirect href="/(auth)/sign-in" />;
return <Stack />;"#,
            gotchas: "There is no server middleware in a local mobile app — auth hydration happens asynchronously on device boot.\nNever render the sign-in screen for 100ms before redirecting home; keep the native splash visible until auth state resolves.\nPair Firebase Auth with `getReactNativePersistence(AsyncStorage)` so sessions survive app kills.",
        },

        // WEEK 4: Local Storage, Offline & Free Firebase Spark Architecture
        SeedTopic {
            slug: "w4-storage-securestore",
            week: 4,
            sort_order: 10,
            category: "State & Offline",
            title: "AsyncStorage, MMKV & Expo SecureStore",
            summary: "Pick the right on-device persistence layer: Keychain/Keystore secrets vs fast synchronous KV cache.",
            est_minutes: 40,
            web_code: r#"// Web: synchronous localStorage / cookies
localStorage.setItem('theme', 'dark');
const theme = localStorage.getItem('theme');"#,
            rn_code: r#"import AsyncStorage from '@react-native-async-storage/async-storage';
import * as SecureStore from 'expo-secure-store';

// Non-sensitive preferences
await AsyncStorage.setItem('theme', 'dark');
// Sensitive tokens / PIN flags (iOS Keychain / Android Keystore)
await SecureStore.setItemAsync('biometric_enabled', 'true');"#,
            gotchas: "NEVER store secrets, API tokens, or session credentials in `AsyncStorage` — it is unencrypted SQLite/files.\n`SecureStore` values are size-limited (~2KB on iOS); store only tokens/keys, not whole JSON blobs.\n`AsyncStorage` is async; if you need sync reads in a Dev Build, use `react-native-mmkv`.",
        },
        SeedTopic {
            slug: "w4-firebase-spark-offline",
            week: 4,
            sort_order: 11,
            category: "State & Offline",
            title: "Firebase Spark Plan (100% Free): Auth, Firestore & Offline Queue",
            summary: "Architect production mobile apps that stay 100% inside Firebase's free Spark tier (no credit card, no Blaze Cloud Functions or Storage).",
            est_minutes: 60,
            web_code: r#"// Web Firebase init
import { initializeApp } from 'firebase/app';
import { getAuth } from 'firebase/auth';
import { getFirestore } from 'firebase/firestore';
export const auth = getAuth(app);
export const db = getFirestore(app);"#,
            rn_code: r#"import { initializeApp } from 'firebase/app';
import { initializeAuth, getReactNativePersistence } from 'firebase/auth';
import { initializeFirestore, persistentLocalCache } from 'firebase/firestore';
import ReactNativeAsyncStorage from '@react-native-async-storage/async-storage';

export const auth = initializeAuth(app, {
  persistence: getReactNativePersistence(ReactNativeAsyncStorage),
});
export const db = initializeFirestore(app, {
  localCache: persistentLocalCache(),
});"#,
            gotchas: "Firebase Spark free quotas: Firestore 1 GiB storage, 50K reads/day, 20K writes/day, Auth 50K MAU — plenty for portfolio apps!\nAvoid Firebase Storage & Cloud Functions (both require upgrading to Blaze billing); use compressed base64 thumbnails (<40KB in Firestore) or Cloudinary's free tier, and enforce integrity via Firestore Security Rules.\nAlways unsubscribe `onSnapshot` listeners on unmount to avoid burning free read quotas.",
        },
        SeedTopic {
            slug: "w4-netinfo-error-states",
            week: 4,
            sort_order: 12,
            category: "State & Offline",
            title: "Offline Detection, Optimistic UI & Resilient Error States",
            summary: "Handle spotty 4G/subway connectivity gracefully with `@react-native-community/netinfo`, retry buttons, and offline banners.",
            est_minutes: 40,
            web_code: r#"// Web: rarely tested offline
window.addEventListener('offline', () => setOffline(true));"#,
            rn_code: r#"import NetInfo from '@react-native-community/netinfo';

useEffect(() => {
  return NetInfo.addEventListener((state) => {
    setIsOffline(!(state.isConnected && state.isInternetReachable !== false));
  });
}, []);
// Render non-blocking top banner: "Offline — changes will sync automatically""#,
            gotchas: "Mobile users lose signal constantly in elevators and subways; never leave an infinite spinner when offline.\n`state.isInternetReachable` can initially be `null` while probing — treat `!== false` carefully to avoid false offline flashes.\nEvery list screen needs 4 explicit states: Loading skeleton, Empty state CTA, Error + Retry, and Offline indicator.",
        },

        // WEEK 5: Native Device APIs & Polish
        SeedTopic {
            slug: "w5-camera-qr-media",
            week: 5,
            sort_order: 13,
            category: "Native APIs",
            title: "Camera, QR Scanning & Client-Side Image Compression",
            summary: "Use `expo-camera`, `expo-image-picker`, and `expo-image-manipulator` to scan QR codes and shrink receipts for free-tier storage.",
            est_minutes: 55,
            web_code: r#"// Web: file input
<input type="file" accept="image/*" capture="environment" onChange={handleFile} />"#,
            rn_code: r#"import * as ImagePicker from 'expo-image-picker';
import * as ImageManipulator from 'expo-image-manipulator';

const picked = await ImagePicker.launchCameraAsync({ quality: 0.7 });
if (!picked.canceled) {
  const thumb = await ImageManipulator.manipulateAsync(
    picked.assets[0].uri,
    [{ resize: { width: 480 } }],
    { compress: 0.55, format: ImageManipulator.SaveFormat.JPEG, base64: true }
  );
  // Safe ~25KB data URI — zero Firebase Storage / Blaze billing needed!
}"#,
            gotchas: "Always declare camera & photo permission strings in `app.json` (`plugins` config) before building APKs.\nHandle the `canAskAgain === false` denied permission case with an explicit button calling `Linking.openSettings()`.\nThrottle `onBarcodeScanned` in `expo-camera` with a ref lock, otherwise a single QR code fires 30 times per second!",
        },
        SeedTopic {
            slug: "w5-location-maps",
            week: 5,
            sort_order: 14,
            category: "Native APIs",
            title: "GPS Location Tracking & Interactive Maps",
            summary: "Request foreground location permissions cleanly, watch GPS coordinates, and render route polylines without surprise billing.",
            est_minutes: 55,
            web_code: r#"navigator.geolocation.watchPosition(
  (pos) => setCoords(pos.coords),
  (err) => console.error(err)
);"#,
            rn_code: r#"import * as Location from 'expo-location';

const { status } = await Location.requestForegroundPermissionsAsync();
if (status !== 'granted') return showPermissionFallback();

const sub = await Location.watchPositionAsync(
  { accuracy: Location.Accuracy.Balanced, distanceInterval: 10 },
  (loc) => appendBreadcrumb(loc.coords)
);
// Remember to call sub.remove() in cleanup!"#,
            gotchas: "Never write every GPS tick straight to Firestore — batch waypoints into a single array/polyline doc on save to stay 100% free on Spark.\nUse `distanceInterval: 10` (meters) so stationary phones don't drain battery.\nEmulators start with no GPS fix until you inject mock coordinates in Android Emulator Extended Controls.",
        },
        SeedTopic {
            slug: "w5-push-biometrics-haptics",
            week: 5,
            sort_order: 15,
            category: "Native APIs",
            title: "Free Expo Push Notifications, Biometrics & Haptics",
            summary: "Send real push notifications without paid Firebase Cloud Functions, plus add FaceID/Fingerprint lock and tactile feedback.",
            est_minutes: 55,
            web_code: r#"// Web: requires Service Worker + VAPID backend server
Notification.requestPermission();"#,
            rn_code: r#"import * as Notifications from 'expo-notifications';
import * as LocalAuthentication from 'expo-local-authentication';
import * as Haptics from 'expo-haptics';

// 1) Free Expo Push API (https://exp.host/--/api/v2/push/send)
const token = (await Notifications.getExpoPushTokenAsync({ projectId })).data;
// 2) Tactile feedback on key actions
await Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Medium);
// 3) Biometric gate
const auth = await LocalAuthentication.authenticateAsync({ promptMessage: 'Unlock ShiftSync' });"#,
            gotchas: "Push notifications do NOT work on iOS Simulators — test on a physical Android/iOS device.\nExpo's Push Service is free and handles FCM/APNs delivery without paying for Firebase Blaze Cloud Functions.\nAlways check `hasHardwareAsync()` and `isEnrolledAsync()` before requiring biometrics, and offer a fallback.",
        },

        // WEEK 6: Animations, Quality & EAS Production Release
        SeedTopic {
            slug: "w6-reanimated-gestures",
            week: 6,
            sort_order: 16,
            category: "Native APIs",
            title: "60fps Animations with Reanimated & Gesture Handler",
            summary: "Move smooth swipe actions, bottom sheets, and layout transitions onto the native UI thread.",
            est_minutes: 50,
            web_code: r#"// Web: CSS transitions / Framer Motion
<motion.div animate={{ scale: pressed ? 0.96 : 1 }} />"#,
            rn_code: r#"import Animated, { useSharedValue, useAnimatedStyle, withSpring } from 'react-native-reanimated';

const scale = useSharedValue(1);
const animStyle = useAnimatedStyle(() => ({
  transform: [{ scale: scale.value }],
}));
// Runs on the native UI thread via worklet — never drops frames during JS work!"#,
            gotchas: "Wrap your root `_layout.tsx` in `<GestureHandlerRootView style={{ flex: 1 }}>` or swipe gestures silently fail on Android.\nNever read `.value` of a `SharedValue` directly during React render; read it inside `useAnimatedStyle`.\nKeep Reanimated babel plugin (if required by your SDK version) last in `babel.config.js`.",
        },
        SeedTopic {
            slug: "w6-firestore-rules-ts-strict",
            week: 6,
            sort_order: 17,
            category: "EAS Build & Release",
            title: "Production Hardening: Firestore Rules, Strict TS & Expo Doctor",
            summary: "Lock down client-side Firebase Spark security rules, enforce strict TypeScript + Zod schemas, and audit native config.",
            est_minutes: 50,
            web_code: r#"// Web: backend API route validates auth & schema
export async function POST(req: Request) {
  const session = await verifySession(req);
  const body = Schema.parse(await req.json());
}"#,
            rn_code: r#"// firestore.rules (enforces auth + schema validation on Spark Plan!)
rules_version = '2';
service cloud.firestore {
  match /databases/{database}/documents {
    match /groups/{groupId} {
      allow read, update: if request.auth != null
        && request.auth.uid in resource.data.memberIds;
      allow create: if request.auth != null
        && request.resource.data.title is string
        && request.resource.data.title.size() <= 80;
    }
  }
}"#,
            gotchas: "Never leave `allow read, write: if true;` in Firestore rules — recruiters WILL check your `firestore.rules` file in GitHub!\nRun `npx tsc --noEmit` and `npx expo-doctor` before every release build.\nValidate every Firestore document at the boundary with Zod so malformed docs never crash screens.",
        },
        SeedTopic {
            slug: "w6-eas-apk-portfolio-ship",
            week: 6,
            sort_order: 18,
            category: "EAS Build & Release",
            title: "EAS Build Free Tier: Shipping Signed Android APKs & Demo Assets",
            summary: "Configure `eas.json` preview profile to build installable `.apk` files in the cloud for free and package recruiter-ready GitHub repos.",
            est_minutes: 55,
            web_code: r#"// Web: push to GitHub -> Vercel auto-deploys URL
vercel --prod"#,
            rn_code: r#"// eas.json (preview profile builds an installable .apk for Android!)
{
  "build": {
    "preview": {
      "distribution": "internal",
      "android": { "buildType": "apk" }
    }
  }
}
// Run on EAS Free Tier:
// npx eas-cli build -p android --profile preview"#,
            gotchas: "Default EAS Android production builds output `.aab` (Play Store bundle), which cannot be sideloaded directly — set `\"buildType\": \"apk\"` in `preview` so anyone can install your portfolio app!\nSet `EXPO_PUBLIC_*` env vars in EAS Secrets or `eas.json` so release APKs don't crash on missing Firebase keys.\nInclude a 45-second screen recording GIF/MP4, architecture diagram, Firestore rules, and direct APK download link in every README.",
        },
    ];

    for t in topics {
        if existing.contains(t.slug) {
            continue;
        }
        toasty::create!(RoadmapTopic {
            slug: t.slug,
            week: t.week,
            sort_order: t.sort_order,
            category: t.category,
            title: t.title,
            summary: t.summary,
            status: "todo",
            est_minutes: t.est_minutes,
            web_code: t.web_code,
            rn_code: t.rn_code,
            gotchas: t.gotchas,
            notes: "",
        })
        .exec(db)
        .await?;
    }
    Ok(())
}

async fn seed_portfolio(db: &mut Db) -> toasty::Result<()> {
    let existing_projects: HashSet<String> = PortfolioProject::all()
        .exec(db)
        .await?
        .into_iter()
        .map(|p| p.slug)
        .collect();

    let existing_milestones: HashSet<(String, u32)> = ProjectMilestone::all()
        .exec(db)
        .await?
        .into_iter()
        .map(|m| (m.project_slug, m.sort_order))
        .collect();

    struct SeedProject {
        slug: &'static str,
        sort_order: u32,
        title: &'static str,
        tagline: &'static str,
        tier: &'static str,
        problem_statement: &'static str,
        firebase_architecture: &'static str,
        native_features: &'static str,
        milestones: &'static [(&'static str, &'static str, &'static str)],
    }

    let projects = [
        SeedProject {
            slug: "splitsnap",
            sort_order: 1,
            title: "SplitSnap",
            tagline: "Real-time group expense & receipt splitter built for friends, roommates, and trips.",
            tier: "App 1 · Foundation (Weeks 2–3)",
            problem_statement: "Friends splitting dinners, trips, or apartment bills struggle to track who paid what, attach receipt proof, and compute minimum settlement transfers without clunky spreadsheets or paywalled apps.",
            firebase_architecture: "100% Free Firebase Spark Plan:\n• Firebase Auth (Email/Password + Guest Anonymous) with AsyncStorage session persistence.\n• Cloud Firestore collections: `groups/{groupId}`, `groups/{groupId}/expenses/{expenseId}` with real-time `onSnapshot` listeners.\n• Zero Firebase Storage (avoids Blaze): receipts are resized on-device via `expo-image-manipulator` to ~480px JPEG (~25–40KB base64 data URI stored directly on the expense doc, OR optional free Cloudinary unsigned upload preset).\n• Pure TypeScript client-side debt-simplification engine (greedy min-cash-flow algorithm) + strict `firestore.rules` checking `request.auth.uid in resource.data.memberIds`.",
            native_features: "Expo Router (Tabs + Modal Add Expense)\nCamera & Gallery Receipt Capture (expo-image-picker)\nOn-Device Image Compression (expo-image-manipulator)\nNative Share Sheet Settlement Summary (Share API)\nHaptic Feedback on Expense Save (expo-haptics)\nSafeArea + KeyboardAvoidingView + Pull-to-Refresh",
            milestones: &[
                ("Core Build", "Expo Router Tabs + Auth Flow", "Set up `(auth)` and `(tabs)` layouts with SplashScreen hydration and persistent Firebase Auth."),
                ("Core Build", "Receipt Capture & On-Device Compression", "Capture receipts with `expo-image-picker` and compress to <40KB base64 via `expo-image-manipulator` (zero Blaze Storage!)."),
                ("Core Build", "Min-Cash-Flow Settlement Algorithm + Unit Tests", "Pure TypeScript split calculator (equal, exact, percentage) with Vitest/Jest edge-case tests."),
                ("Firebase Spark", "Strict Firestore Security Rules", "Deploy `firestore.rules` enforcing group membership, numeric bounds, and thumbnail byte-size limits."),
                ("Production Readiness", "Offline, Loading, Empty & Error States", "Add NetInfo offline banner, Firestore local cache, skeleton rows, and retry UI on every screen."),
                ("Production Readiness", "Strict TypeScript + Zod Boundary Validation", "Zero `any`, `strict: true`, and Zod schemas parsing all Firestore snapshots safely."),
                ("Release & Portfolio", "EAS Preview Android APK Build", "Configure `eas.json` preview profile (`buildType: apk`) and verify install on a real Android device."),
                ("Release & Portfolio", "60s Demo Video & Recruiter README", "Record real-device walkthrough, add architecture diagram, Firestore rules snippet, and APK link."),
            ],
        },
        SeedProject {
            slug: "trailpulse",
            sort_order: 2,
            title: "TrailPulse",
            tagline: "Offline-first GPS route tracker, map journal, and QR checkpoint logger for runs & commutes.",
            tier: "App 2 · Native & Offline (Weeks 4–5)",
            problem_statement: "Runners, cyclists, and urban explorers lose signal on trails or subways, causing web apps and naive mobile trackers to drop GPS coordinates, crash maps, or fail check-ins when offline.",
            firebase_architecture: "100% Free Firebase Spark Plan:\n• Firebase Auth (Email/Password) + Firestore `persistentLocalCache()`.\n• Bandwidth & Quota-Safe Data Model: GPS breadcrumbs are recorded in local memory/AsyncStorage during an active session, simplified with Douglas-Peucker / encoded polyline, and written as ONE Firestore document per completed route (1 write instead of 1,000!).\n• QR Checkpoint Codes: deterministic signed payload (`trailpulse://check-in/{spotId}`) scanned offline via `expo-camera`, queued in AsyncStorage, and flushed to Firestore once NetInfo detects connectivity.\n• Zero Google Maps billing risk: use OpenStreetMap / Carto dark raster tiles via `<UrlTile>` inside `react-native-maps`.",
            native_features: "Foreground GPS Tracking (expo-location watchPositionAsync)\nInteractive Dark Map + Route Polylines (react-native-maps + OSM UrlTile)\nQR Code Checkpoint Scanner (expo-camera with scan lock)\nOffline Sync Queue & Connectivity Banner (NetInfo + AsyncStorage)\nDistance, Pace & Elevation Telemetry Summary\nGraceful Permission Denied -> Linking.openSettings() UX",
            milestones: &[
                ("Core Build", "GPS Breadcrumb Recorder & Haversine Stats", "Track live distance, elapsed timer, and average pace via `expo-location` with `distanceInterval: 10`."),
                ("Core Build", "Interactive Map with Polyline & Free OSM Tiles", "Render live route polyline and start/end markers using free tile layers (no paid Maps billing)."),
                ("Core Build", "QR Checkpoint Scanner with Debounce Lock", "Scan route checkpoints using `expo-camera`, with haptic confirmation and denied-permission settings fallback."),
                ("Firebase Spark", "Offline Sync Queue & Batched Firestore Writes", "Queue offline routes/check-ins locally and sync as compact single-document writes with strict `firestore.rules`."),
                ("Production Readiness", "Permission Fallbacks & Background/Error Resilience", "Handle denied GPS/camera permissions, zero-GPS emulator states, and mid-run app restarts cleanly."),
                ("Production Readiness", "Strict TypeScript + FlatList Route History", "Virtualized history feed with search/filter, Zod validation, and zero `tsc --noEmit` errors."),
                ("Release & Portfolio", "EAS Preview Android APK Build", "Verify GPS, maps, camera permissions in `app.json` and install the signed EAS `.apk` on device."),
                ("Release & Portfolio", "Real-World Field Demo Video & README", "Showcase airplane-mode recording -> reconnect sync in a short demo video + README."),
            ],
        },
        SeedProject {
            slug: "shiftsync",
            sort_order: 3,
            title: "ShiftSync",
            tagline: "Production-grade team shift swapper & incident alert hub with biometrics, push & deep links.",
            tier: "App 3 · Production Capstone (Weeks 5–6)",
            problem_statement: "Small teams (cafes, clinics, retail, ops) coordinate shift swaps and urgent coverage alerts in messy group chats where approvals get buried, schedules desync, and sensitive staff contacts sit unsecured.",
            firebase_architecture: "100% Free Firebase Spark Plan:\n• Firebase Auth + Firestore RBAC (`teams/{teamId}/members/{uid}` storing `role: 'manager' | 'staff'`, `shifts/{shiftId}`, `swapRequests/{reqId}`, `pushTokens/{uid}`).\n• Strict Role-Based `firestore.rules`: only `manager` can approve swaps or publish shifts; `staff` can only create swap requests for their own assigned shifts — zero Cloud Functions required!\n• 100% Free Push Notifications (No Blaze Functions!): app registers Expo Push Tokens in Firestore; when a manager approves a swap or posts an urgent shift alert, the client invokes Expo's free Push API (`https://exp.host/--/api/v2/push/send`) for target team tokens with a deep-link payload (`shiftsync://shifts/{id}`).\n• Biometric App Lock flag stored in `expo-secure-store`.",
            native_features: "Push Notifications + Deep Linking to Shift Detail (expo-notifications + Expo Router)\nBiometric App Lock (expo-local-authentication + expo-secure-store)\nSwipe-to-Claim / Swipe-to-Approve Gestures (Reanimated + Gesture Handler)\nReal-Time Shift Calendar & Conflict Detection (Firestore onSnapshot)\nRole-Based Manager vs Staff Views\nProduction Error Boundary & Diagnostics Screen",
            milestones: &[
                ("Core Build", "Team Onboarding, Invite Code & RBAC UI", "Create/join a team with 6-char invite code; render distinct Manager vs Staff workflows."),
                ("Core Build", "Swipeable Shift Cards with Reanimated & Gesture Handler", "60fps UI-thread swipe-to-claim and swipe-to-approve interactions with haptic feedback."),
                ("Core Build", "Biometric Lock Screen (FaceID / Fingerprint)", "Optional biometric gate persisted in `expo-secure-store` with hardware/enrollment fallback."),
                ("Firebase Spark", "Role-Based Firestore Rules + Free Expo Push Flow", "Enforce manager/staff permissions in `firestore.rules` and trigger real Expo Push Notifications with deep links."),
                ("Production Readiness", "Deep Link Handling & Notification Tap Routing", "Tapping a push notification opens `app/shifts/[id].tsx` directly from cold start or background."),
                ("Production Readiness", "Full Quality Pass (Strict TS, Offline, Error Boundary, Expo Doctor)", "Zero `tsc` errors, zero `expo-doctor` issues, offline banner, and global React Error Boundary."),
                ("Release & Portfolio", "Signed EAS Android Preview APK & Release Notes", "Build and smoke-test final installable APK on a physical device including live push delivery."),
                ("Release & Portfolio", "Capstone Case Study README & 90s Loom Demo", "Document free-tier Spark architecture tradeoffs, security rules, screenshots, demo video, and APK link."),
            ],
        },
    ];

    for p in projects {
        if !existing_projects.contains(p.slug) {
            toasty::create!(PortfolioProject {
                slug: p.slug,
                sort_order: p.sort_order,
                title: p.title,
                tagline: p.tagline,
                tier: p.tier,
                status: "not_started",
                problem_statement: p.problem_statement,
                firebase_architecture: p.firebase_architecture,
                native_features: p.native_features,
                github_url: "",
                apk_url: "",
                notes: "",
            })
            .exec(db)
            .await?;
        }

        for (idx, (category, title, detail)) in p.milestones.iter().enumerate() {
            let sort_order = (idx + 1) as u32;
            if existing_milestones.contains(&(p.slug.to_owned(), sort_order)) {
                continue;
            }
            toasty::create!(ProjectMilestone {
                project_slug: p.slug,
                sort_order,
                category: *category,
                title: *title,
                detail: *detail,
                done: false,
            })
            .exec(db)
            .await?;
        }
    }

    Ok(())
}

async fn seed_flex_presets(db: &mut Db) -> toasty::Result<()> {
    let existing = FlexPreset::all().exec(db).await?;
    if !existing.is_empty() {
        return Ok(());
    }

    let presets = [
        ("RN Default Screen Stack", "column", "flex-start", "stretch", 12, 16, true, 3, false),
        ("App Top Header Bar", "row", "space-between", "center", 8, 12, true, 3, false),
        ("Centered Auth Card", "column", "center", "center", 12, 24, true, 3, false),
        ("Bottom Action Dock", "row", "space-between", "flex-end", 12, 16, true, 2, true),
        ("Equal Split Row (flex: 1)", "row", "flex-start", "stretch", 8, 12, false, 4, true),
    ];

    for (name, dir, jc, ai, gap, pad, safe, count, flex_one) in presets {
        toasty::create!(FlexPreset {
            name,
            flex_direction: dir,
            justify_content: jc,
            align_items: ai,
            gap,
            padding: pad,
            safe_area: safe,
            item_count: count,
            item_flex_one: flex_one,
        })
        .exec(db)
        .await?;
    }
    Ok(())
}

async fn seed_gotcha_drills(db: &mut Db) -> toasty::Result<()> {
    let existing: HashSet<String> = GotchaDrill::all()
        .exec(db)
        .await?
        .into_iter()
        .map(|d| d.slug)
        .collect();

    struct SeedDrill {
        slug: &'static str,
        sort_order: u32,
        category: &'static str,
        title: &'static str,
        buggy_code: &'static str,
        option_a: &'static str,
        option_b: &'static str,
        option_c: &'static str,
        option_d: &'static str,
        correct_option: &'static str,
        explanation: &'static str,
        fixed_code: &'static str,
    }

    let drills = [
        SeedDrill {
            slug: "bare-text-crash",
            sort_order: 1,
            category: "Text & Styling",
            title: "The Conditional Zero Red-Screen Crash",
            buggy_code: r#"function Badge({ unreadCount }: { unreadCount: number }) {
  return (
    <View className="px-2 py-1 bg-cyan-500 rounded-full">
      {unreadCount && <Text>{unreadCount} new</Text>}
    </View>
  );
}"#,
            option_a: "`rounded-full` is unsupported on `<View>` in NativeWind.",
            option_b: "When `unreadCount` is `0`, React renders the bare number `0` directly inside `<View>`, throwing a fatal RN crash.",
            option_c: "`<Text>` cannot interpolate numbers inside JSX template strings.",
            option_d: "`px-2` and `py-1` conflict on Android.",
            correct_option: "B",
            explanation: "In React Web, `{0 && ...}` quietly renders `0` into the DOM. In React Native, ANY bare string or number directly inside `<View>` causes a hard runtime crash: 'Text strings must be rendered within a <Text> component.' Always coerce with `unreadCount > 0 && ...`.",
            fixed_code: r#"{unreadCount > 0 && <Text>{unreadCount} new</Text>}"#,
        },
        SeedDrill {
            slug: "text-cascade-myth",
            sort_order: 2,
            category: "Text & Styling",
            title: "Invisible White Text on Dark Card",
            buggy_code: r#"function Header() {
  return (
    <View className="bg-zinc-900 p-4 text-white">
      <Text className="font-bold">RN Dojo</Text>
      <Text>Welcome back!</Text>
    </View>
  );
}"#,
            option_a: "`bg-zinc-900` overrides text color on iOS.",
            option_b: "`font-bold` cannot be used without a custom font.",
            option_c: "Text styles do NOT cascade from `<View>` to `<Text>` in React Native — both `<Text>` elements stay black!",
            option_d: "`<View>` requires `flex-1` to display children.",
            correct_option: "C",
            explanation: "Unlike CSS on the web, React Native has NO style inheritance from `<View>` to `<Text>`. You must put `text-white` (or `color`) directly on `<Text>` (or a parent `<Text>`).",
            fixed_code: r#"<View className="bg-zinc-900 p-4">
  <Text className="text-white font-bold">RN Dojo</Text>
  <Text className="text-zinc-300">Welcome back!</Text>
</View>"#,
        },
        SeedDrill {
            slug: "remote-image-zero",
            sort_order: 3,
            category: "Layout",
            title: "The Disappearing Remote Avatar",
            buggy_code: r#"function Avatar({ url }: { url: string }) {
  return (
    <View className="items-center">
      <Image source={{ uri: url }} className="rounded-full" />
    </View>
  );
}"#,
            option_a: "Remote `<Image source={{ uri }} />` renders at 0x0 unless explicit `width` and `height` are provided.",
            option_b: "`source` must be a plain string: `source={url}`.",
            option_c: "`Image` cannot be placed inside a `<View>` with `items-center`.",
            option_d: "HTTPS URLs require an extra permission in `app.json`.",
            correct_option: "A",
            explanation: "On the web, `<img>` auto-sizes to the downloaded image's intrinsic dimensions. In React Native, remote `uri` images have 0x0 layout dimensions unless you specify explicit `width` & `height` (e.g. `w-14 h-14`).",
            fixed_code: r#"<Image source={{ uri: url }} className="w-14 h-14 rounded-full" />"#,
        },
        SeedDrill {
            slug: "flex-row-assumption",
            sort_order: 4,
            category: "Layout",
            title: "Navbar Buttons Stacked Vertically",
            buggy_code: r#"function ActionBar() {
  return (
    <View className="flex justify-between items-center p-4">
      <Pressable><Text className="text-white">Cancel</Text></Pressable>
      <Pressable><Text className="text-cyan-400">Save</Text></Pressable>
    </View>
  );
}"#,
            option_a: "`justify-between` doesn't work inside `<View>`.",
            option_b: "React Native defaults to `flexDirection: 'column'`, so `flex` alone stacks items vertically instead of side-by-side.",
            option_c: "`Pressable` always takes `width: 100%`.",
            option_d: "`items-center` forces vertical stacking.",
            correct_option: "B",
            explanation: "Every `<View>` in React Native is already `display: flex` with `flexDirection: 'column'`. Adding `flex-row` is mandatory whenever you want a horizontal layout.",
            fixed_code: r#"<View className="flex-row justify-between items-center p-4">...</View>"#,
        },
        SeedDrill {
            slug: "nested-scrollview-flatlist",
            sort_order: 5,
            category: "Lists & Perf",
            title: "Frozen Virtualization & YellowBox Warning",
            buggy_code: r#"function FeedScreen({ items }: { items: Post[] }) {
  return (
    <ScrollView className="flex-1">
      <Text className="text-white text-2xl p-4">Feed</Text>
      <FlatList
        data={items}
        keyExtractor={(i) => i.id}
        renderItem={({ item }) => <PostCard post={item} />}
      />
    </ScrollView>
  );
}"#,
            option_a: "`FlatList` cannot render custom components like `<PostCard>`.",
            option_b: "Nesting a vertical `FlatList` inside a vertical `ScrollView` breaks virtualization and triggers a runtime warning.",
            option_c: "`keyExtractor` must return a number, not a string.",
            option_d: "`ScrollView` must not have `flex-1`.",
            correct_option: "B",
            explanation: "Never nest same-orientation VirtualizedLists inside a `ScrollView`. Put your header directly in `FlatList`'s `ListHeaderComponent` prop!",
            fixed_code: r#"<FlatList
  data={items}
  keyExtractor={(i) => i.id}
  ListHeaderComponent={<Text className="text-white text-2xl p-4">Feed</Text>}
  renderItem={({ item }) => <PostCard post={item} />}
/>"#,
        },
        SeedDrill {
            slug: "textinput-onchange-event",
            sort_order: 6,
            category: "Events & Forms",
            title: "TextInput Crashes When Typing",
            buggy_code: r#"function EmailField({ email, setEmail }: Props) {
  return (
    <TextInput
      value={email}
      onChange={(e) => setEmail(e.target.value)}
      placeholder="you@domain.com"
    />
  );
}"#,
            option_a: "`TextInput` doesn't accept a `value` prop.",
            option_b: "`e.target.value` is web DOM API — RN `TextInput` uses `onChangeText={(text) => setEmail(text)}` (or `e.nativeEvent.text`).",
            option_c: "`placeholder` must be passed inside `style`.",
            option_d: "`TextInput` must be wrapped in `<form>`.",
            correct_option: "B",
            explanation: "React Native's `onChange` passes a native synthetic event without `e.target.value`. Always use `onChangeText={setEmail}` which directly hands you the string!",
            fixed_code: r#"<TextInput
  value={email}
  onChangeText={setEmail}
  keyboardType="email-address"
  autoCapitalize="none"
  placeholder="you@domain.com"
/>"#,
        },
        SeedDrill {
            slug: "core-safeareaview-android",
            sort_order: 7,
            category: "Native & Platform",
            title: "Header Hidden Behind Android Status Bar",
            buggy_code: r#"import { SafeAreaView, Text } from 'react-native';

export function HomeScreen() {
  return (
    <SafeAreaView className="flex-1 bg-zinc-950">
      <Text className="text-white text-xl">Home</Text>
    </SafeAreaView>
  );
}"#,
            option_a: "`SafeAreaView` imported from core `react-native` only works on iOS and is a no-op on Android.",
            option_b: "Android doesn't have status bars in Expo.",
            option_c: "`flex-1` disables safe area padding.",
            option_d: "`Text` needs `position: 'absolute'`.",
            correct_option: "A",
            explanation: "Core `react-native`'s `SafeAreaView` is iOS-only (and deprecated). Always import `SafeAreaView` (or `useSafeAreaInsets`) from `react-native-safe-area-context`.",
            fixed_code: r#"import { SafeAreaView } from 'react-native-safe-area-context';
// Works reliably on both iOS notch/Dynamic Island & Android edge-to-edge!"#,
        },
        SeedDrill {
            slug: "stack-useeffect-stale",
            sort_order: 8,
            category: "Navigation",
            title: "Stale List After Navigating Back",
            buggy_code: r#"// On /expenses screen (pushed /expenses/new on top, then router.back())
export default function ExpensesScreen() {
  const [items, setItems] = useState<Expense[]>([]);
  useEffect(() => {
    loadExpenses().then(setItems);
  }, []);
  return <ExpenseList items={items} />;
}"#,
            option_a: "`useState` cannot hold arrays in Hermes.",
            option_b: "Native Stack keeps previous screens mounted in memory, so `useEffect([], [])` does NOT re-run when navigating back.",
            option_c: "`router.back()` reloads the entire app.",
            option_d: "Promises are not supported in `useEffect`.",
            correct_option: "B",
            explanation: "Unlike browser page unloads, mobile Native Stacks keep underlying screens mounted. Use `useFocusEffect` (or Firestore `onSnapshot` / TanStack Query focus refetch) to stay fresh when returning.",
            fixed_code: r#"useFocusEffect(
  useCallback(() => {
    loadExpenses().then(setItems);
  }, [])
);"#,
        },
        SeedDrill {
            slug: "asyncstorage-secrets",
            sort_order: 9,
            category: "Native & Platform",
            title: "Insecure Token Storage in Production",
            buggy_code: r#"import AsyncStorage from '@react-native-async-storage/async-storage';

async function saveBiometricPin(pinHash: string, refreshToken: string) {
  await AsyncStorage.setItem('pin_hash', pinHash);
  await AsyncStorage.setItem('refresh_token', refreshToken);
}"#,
            option_a: "`AsyncStorage` only works on Android.",
            option_b: "`AsyncStorage` is unencrypted plaintext storage — sensitive tokens/secrets belong in `expo-secure-store` (Keychain/Keystore).",
            option_c: "`AsyncStorage.setItem` is synchronous and shouldn't be awaited.",
            option_d: "Keys cannot contain underscores.",
            correct_option: "B",
            explanation: "AsyncStorage is backed by unencrypted files/SQLite. Always use `expo-secure-store` for sensitive tokens, biometric flags, or credentials.",
            fixed_code: r#"import * as SecureStore from 'expo-secure-store';
await SecureStore.setItemAsync('refresh_token', refreshToken);"#,
        },
        SeedDrill {
            slug: "stylesheet-shorthand-units",
            sort_order: 10,
            category: "Layout",
            title: "StyleSheet Crash on CSS Shorthand & vh",
            buggy_code: r#"const styles = StyleSheet.create({
  card: {
    height: '100vh',
    border: '1px solid #334155',
    padding: '16px 24px',
  },
});"#,
            option_a: "`StyleSheet.create` only accepts hex colors without `#`.",
            option_b: "RN `StyleSheet` rejects CSS units (`100vh`, `16px`) and shorthand strings (`border`, multi-value `padding`) — use unitless numbers and explicit properties.",
            option_c: "`StyleSheet.create` must be called inside the component body.",
            option_d: "`card` is a reserved key name in React Native.",
            correct_option: "B",
            explanation: "React Native's StyleSheet is JS objects mapped to Yoga/native properties, NOT a CSS parser. Use `flex: 1`, `borderWidth: 1`, `borderColor: '#334155'`, `paddingVertical: 16`, `paddingHorizontal: 24` (or use NativeWind utility classes).",
            fixed_code: r#"const styles = StyleSheet.create({
  card: {
    flex: 1,
    borderWidth: 1,
    borderColor: '#334155',
    paddingVertical: 16,
    paddingHorizontal: 24,
  },
});"#,
        },
    ];

    for d in drills {
        if existing.contains(d.slug) {
            continue;
        }
        toasty::create!(GotchaDrill {
            slug: d.slug,
            sort_order: d.sort_order,
            category: d.category,
            title: d.title,
            buggy_code: d.buggy_code,
            option_a: d.option_a,
            option_b: d.option_b,
            option_c: d.option_c,
            option_d: d.option_d,
            correct_option: d.correct_option,
            explanation: d.explanation,
            fixed_code: d.fixed_code,
            attempts: 0,
            missed: 0,
            solved: false,
        })
        .exec(db)
        .await?;
    }
    Ok(())
}
