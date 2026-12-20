# AtlasStones ✨ أحجار الانتقال

مود أحجار انتقال (Teleport Stones) لعميل **Starling 0.9.3** (المبني على Sunrise) في Minecraft 26.3 على أندرويد ARM64. اصنع حجرًا، حطّه في مكان، وانتقل بين أحجارك بضغطة — **بدون أي تكلفة XP**.

**الإصدار الحالي: 0.1.6** — مجرّب ويعمل على التابلت (19 ديسمبر 2026).

## التصنيع

حجر الانتقال يُصنع من مواد سهلة: **8 كوبلستون (Cobblestone) حول سبيكة حديد واحدة (Iron Ingot)** في طاولة التصنيع:

```
C C C
C I C
C C C
```

`C` = كوبلستون، `I` = سبيكة حديد. الحجر يضيء (مستوى إضاءة 7) ويُكسَر بالمعول ويسقط نفسه.

## طريقة الاستخدام

- **وضع الحجر:** أول ما تحط الحجر في العالم يتسجل تلقائيًا باسم «حجر 1»، «حجر 2»... وتوصلك رسالة تأكيد. السجل ينحفظ لكل عالم على حدة، والأسماء العربية مدعومة.
- **الانتقال:** اضغط على الحجر **بيد فاضية** (ضغطة عادية) وبتنتقل للوجهة المختارة. الانتقال **بدون XP** ويشتغل حتى **بين الأبعاد** (العالم العادي / النذر / الإند).
- **اختيار الوجهة:** اضغط على الحجر وأنت **منحنٍ (Sneak)** وبيد فاضية؛ كل ضغطة تبدّل الوجهة ويظهر في الشات سطر واحد فقط: «منطقة الخشب الأسود ▶ الوجهة». بعدها اضغط ضغطة عادية للانتقال لها.
- **الرجوع السريع:** إذا ضغطت ضغطة عادية **بدون ما تختار وجهة**، بيرجعك المود لآخر حجر انتقلت منه. كذا تقدر تروح وترجع بين حجرين بضغطات عادية بس، واختيار وجهة بالانحناء يلغي الرجوع التلقائي لتلك الرحلة.
- **تسمية الحجر:** سمِّ **أي غرض** في السندان (Anvil) بالاسم اللي تبغاه — بطاقة اسم (Name Tag)، سيف، معول، أي شي — امسكه بيدك، واضغط على الحجر وأنت منحنٍ — بياخذ الحجر الاسم وينحفظ. **الغرض ما يُستهلك**، تقدر تعيد استخدامه.
- **إزالة الحجر:** اكسر الحجر وبينشال من السجل تلقائيًا.

> ملاحظة: بطاقة الاسم تشتغل للتسمية بس مو شرط — أي غرض مسمّى في السندان يكفي، فما تحتاج تدوّر بطاقة نادرة. (بطاقات الاسم ما تنصنع في الفانيلا؛ تلقاها من الصيد أو صناديق الدنجن أو قروي أمين مكتبة Master مقابل 20 زمردة.)

## التثبيت

1. نزّل ملف `atlasstones.smod` من الإصدارات (Releases).
2. افتح الملف بتطبيق Starling لاستيراده.
3. داخل اللعبة: **Options > Mods > Compile** وانتظر انتهاء التجميع (إذا طلب منك الاختيار، اختر **Use GitHub**).
4. أعد تشغيل اللعبة وادخل عالمك.
5. بعد كل تحديث لـStarling أعد Compile.

## المتطلبات

- Starling **0.9.3** (Sunrise) — Minecraft **26.3** — جهاز ARM64
- المود أصلي (native) بلغة Rust بصيغة `.smod`، ويُبنى على جهازك عبر Compile
- في اللعب الجماعي: المود لازم يكون عند السيرفر وكل اللاعبين المنضمين

## حدود معروفة

- لا توجد قائمة اختيار على الشاشة حاليًا (واجهة الشاشات مختلفة بين Sunrise Nightly وStarling 0.9.3)؛ الاختيار يكون بالتبديل عبر ضغطات الانحناء.
- الأحجار اللي تنشال بانفجار أو مكبس أو ماء ما تنشال من السجل إلا عند محاولة انتقال لها داخل نفس البُعد.
- لا توجد ملكية أو صلاحيات لكل لاعب بعد: أي لاعب يقدر يستخدم الأحجار ويسمّيها.
- لا يوجد وقت انتظار (Cooldown) ولا جزيئات/أصوات بعد.

## البناء من المصدر

```bash
cargo sunrise-mod check
cargo sunrise-mod build
# الناتج: target/sunrise-mod/atlasstones.smod
```

الكود في `src/lib.rs`، والبيان في `sunrise-mod.toml`، وتعريف البلوك والوصفة في `data/`، والأصول في `assets/`. لا تعدّل تثبيتات `[native]` يدويًا؛ الأداة تديرها.

---

# AtlasStones ✨ Teleport Stones (English)

A teleport-stones mod for **Starling 0.9.3** (Sunrise-based), Minecraft 26.3, Android ARM64. Craft a stone, place it somewhere, and travel between your stones with a click — **no XP cost**.

**Current version: 0.1.6** — tested and working on a tablet (19 Dec 2026).

## Crafting

The teleport stone uses easy materials: **8 cobblestone around 1 iron ingot** in a crafting table:

```
C C C
C I C
C C C
```

`C` = cobblestone, `I` = iron ingot. The stone glows (light level 7), is mined with a pickaxe, and drops itself.

## How to use

- **Placing a stone:** it registers automatically as «حجر 1» (Stone 1), «حجر 2», … with a confirmation message. The registry is saved per world, and Arabic names are supported.
- **Teleporting:** click a stone with an **empty hand** (plain click) to travel to the selected destination. Teleporting costs **no XP** and works **cross-dimension** (Overworld / Nether / End).
- **Choosing a destination:** **sneak-click** a stone with an empty hand; each click cycles the destination and shows a single chat line: «منطقة الخشب الأسود ▶ الوجهة» ("Dark Oak Area ▶ Destination"). Then plain-click to travel there.
- **Quick return:** a plain click **without selecting a destination** returns you to the last stone you teleported from. So you can ping-pong between two stones with plain clicks only; sneak-selecting a destination overrides the automatic return for that trip.
- **Renaming a stone:** rename **any item** on an anvil — a name tag, a sword, a pickaxe, anything — hold it, and sneak-click the stone: it takes that name and keeps it. **The item is not consumed** and can be reused.
- **Removing a stone:** break it and it is unregistered automatically.

> Note: a name tag works for renaming but is not required — any anvil-renamed item will do, so there is no need to hunt for a rare tag. (Name tags are not craftable in vanilla; find them by fishing, in dungeon chests, or from a master-level Librarian for 20 emeralds.)

## Install

1. Download `atlasstones.smod` from Releases.
2. Open the file with the Starling app to import it.
3. In game: **Options > Mods > Compile** and wait for compilation to finish (choose **Use GitHub** if prompted).
4. Restart the game and enter your world.
5. Re-run Compile after every Starling update.

## Requirements

- Starling **0.9.3** (Sunrise) — Minecraft **26.3** — ARM64 device
- Native Rust mod in `.smod` format, compiled on your device via Compile
- Multiplayer: the mod is needed on the server and on every joining client

## Known limits

- No on-screen destination menu yet (the screen API differs between Sunrise Nightly and Starling 0.9.3); selection is by sneak-click cycling.
- Stones removed by explosion, piston, or water stay registered until a same-dimension teleport attempt prunes them.
- No per-player ownership/permissions yet: anyone can use and rename stones.
- No cooldown, particles, or sound yet.

## Build from source

```bash
cargo sunrise-mod check
cargo sunrise-mod build
# Output: target/sunrise-mod/atlasstones.smod
```

Code lives in `src/lib.rs`, the manifest in `sunrise-mod.toml`, block/recipe data in `data/`, and assets in `assets/`. Do not hand-edit the `[native]` pins; the tool manages them.
