<p align="center">
  <img src="assets/app-icon/procraft-1024.png" alt="أيقونة التطبيق: فرشاة رسم على مربّع أسود، بتدرّج من الدافئ إلى البارد" width="128">
</p>

<h1 align="center">المرسم (ProCraft)</h1>

<p align="center">
  <b>تطبيق رسم مفتوح المصدر لأجهزة أندرويد اللوحية وويندوز ولينكس، بمحرّك خاص مكتوب بلغة Rust وعارض GPU: واجهة Kotlin/Jetpack Compose على أندرويد، والواجهة نفسها بـ egui على سطح المكتب.</b><br>
  فرش حساسة للضغط، وطبقات بأوضاع مزج، وتعديلات، وتحديد وتحويل، ورسوم متحركة، ورسم ثلاثي الأبعاد، مكتوبة من الصفر.
</p>

<p align="center">
  <sub>هذا المستودع نسخة من المشروع الأصلي <a href="https://github.com/bearcraft-studios/procraft">bearcraft-studios/procraft</a>، وهو الأساس الذي بُني عليه المرسم (ProCraft)، والتنزيل من إصدارات هذا المستودع.</sub>
</p>

<p align="center">
  <a href="https://github.com/moinstinct1-creator/procraft/releases"><img src="https://raw.githubusercontent.com/Kunzisoft/Github-badge/main/get-it-on-github.png" alt="احصل عليه من GitHub" height="60"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/moinstinct1-creator/procraft"><img src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" alt="احصل عليه من Obtainium" height="60"></a>
  <a href="https://discord.gg/gypGes3Uca"><img src="docs/images/discord-badge.svg" alt="انضمّ إلينا على Discord" height="60"></a>
</p>

<p align="center">
  <a href="https://discord.gg/gypGes3Uca"><img alt="Discord: انضمّ إلى المجتمع" src="https://img.shields.io/badge/Discord-join%20the%20community-5865F2?style=flat&logo=discord&logoColor=white"></a>
  <img alt="المحرّك: Rust" src="https://img.shields.io/badge/engine-Rust-lightblue?style=flat&logo=rust&logoColor=white">
  <img alt="العارض: wgpu" src="https://img.shields.io/badge/renderer-wgpu-lightblue?style=flat">
  <img alt="الواجهة: Kotlin و Jetpack Compose" src="https://img.shields.io/badge/UI-Kotlin%20%C2%B7%20Jetpack%20Compose-blue?style=flat">
  <img alt="الحد الأدنى: Android 8 (API 26)" src="https://img.shields.io/badge/min-Android%208%20%28API%2026%29-blue?style=flat">
  <img alt="الهدف: Android 16 (API 36)" src="https://img.shields.io/badge/target-Android%2016%20%28API%2036%29-blue?style=flat">
  <img alt="الرخصة: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat">
  <img alt="سطح المكتب: ويندوز ولينكس" src="https://img.shields.io/badge/desktop-Windows%20%C2%B7%20Linux-blue?style=flat">
  <img alt="الحالة: بيتا" src="https://img.shields.io/badge/status-beta-lightblue?style=flat">
</p>

<p align="center">
  <sub>من صفحة <a href="https://github.com/moinstinct1-creator/procraft/releases">الإصدارات</a>: تأخذ الأجهزة اللوحية العاملة بأندرويد ملف <code>arm64.apk</code> (وملف <code>legacy-armeabi-v7a.apk</code> للأجهزة اللوحية القديمة ذات المعالج 32 بت فقط)، أو Obtainium للتحديثات؛ وويندوز يأخذ مثبّت <code>windows-x64</code> بصيغة <code>.msi</code> أو النسخة المحمولة <code>.zip</code> (وملفات <code>windows-arm64</code> للحواسيب المحمولة العاملة بمعالجات ARM فقط، مثل Snapdragon: وأي حاسوب آخر يعرض رسالة «This app can't run on your PC»)؛ ولينكس يأخذ <code>.AppImage</code> أو <code>.deb</code> أو <code>.tar.gz</code> (وتستخدم مقاطع الفيديو وملفات PDF هناك أداتَي النظام <code>ffmpeg</code> و<code>poppler-utils</code>)؛ والآيباد يأخذ <code>ipados-unsigned.ipa</code> مع أداة تثبيت جانبي (<a href="#التركيب-على-الآيباد">الطريقة</a>).</sub>
</p>

<p align="center">
  <a href="#الرسم">الرسم</a> ·
  <a href="#الطبقات-والألوان">الطبقات والألوان</a> ·
  <a href="#التعديلات-والتحويل">التعديلات والتحويل</a> ·
  <a href="#الإجراءات">الإجراءات</a> ·
  <a href="#الميزات-المخططة">الميزات المخططة</a> ·
  <a href="#تعليمات-البناء">البناء</a>
</p>

<br>

<p align="center">
  <img src="docs/images/demo.webp" alt="لوحة الغسق مرسومة في المرسم من لوحة بيضاء وبالسرعة التي يرسم بها إنسان: اختيار الفرشاة الهوائية الناعمة من مكتبة الفرش وضبط حجمها؛ واختيار الألوان على مربّع Classic؛ وتعبئة السماء بالنيلي بسحب اللون إلى اللوحة ثم التلوين الهوائي بشرائط من البنفسجي والأرجواني والبرتقالي والذهبي؛ ثم طبقة للتوهّج وأخرى للشمس، ودائرة تُثبَّت مستديرة وتُملأ؛ وتحديد سلسلتَي تلال وتعبئتهما؛ ووضع الصنوبر والطيور بالحبر؛ ثم نثر النجوم وتوهيجها بأداة Bloom؛ ولوحة الطبقات مفتوحة على طبقاتها السبع" width="100%">
  <br>
  <sub><b>الغسق</b>، مرسوم من لوحة بيضاء على جهاز Lenovo Legion Tab: مكتبة الفرش، ومنتقي اللون، والطبقات، وشمس تُثبَّت مستديرة وتُملأ، وتلال تُملأ بالطريقة نفسها، وصنوبر، ونجوم مع أداة Bloom. المدة نحو 1:20؛ و<a href="docs/images/demo.mp4">الفيديو الكامل</a> (MP4، مدته 2:21) يعرض كل قائمة بسرعة قريبة من الحقيقية. كل خط في الرسم خط بقلم وضغط، مُهيَّأ في بدايته ونهايته، يشغّله <a href="tools/showcase">سكربت العرض</a>.</sub>
</p>

<br>

<p align="center">
  <img src="docs/images/canvas.jpg" alt="الغسق مكتملًا على اللوحة: سماء من النيلي العميق عبر البنفسجي والأرجواني والبرتقالي إلى الذهبي، وشمس باهتة بتوهّج ناعم، وطيور، وسلسلتا تلال بنفسجية مع صنوبر داكن، ونجوم؛ والشريط العلوي يحمل المعرض والأدوات، والشريط الجانبي يحمل منزلقَي الحجم والعتامة والتراجع والإعادة" width="100%">
  <br>
  <sub>اللوحة: الأدوات في أعلى الشاشة، والحجم والعتامة في الشريط الجانبي، والشاشة كلها للرسم.</sub>
</p>

<br>

## الرسم

<table>
<tr>
<td width="50%"><img src="docs/images/brushes.jpg" alt="مكتبة الفرش فوق لوحة الغسق: المجموعات Sketching وInking وDrawing وPainting (المختارة) وWatercolour وCalligraphy وAirbrushing وSpray Paint وCharcoals وTextures وAbstract، ولكل منها أيقونتها، وفرش مجموعة Painting ومعها خط معاينة لكل فرشاة"><br><sub>مكتبة الفرش: إحدى عشرة مجموعة من فرشنا، لكل فرشاة خط معاينة.</sub></td>
<td width="50%"><img src="docs/images/studio.jpg" alt="استوديو الفرشاة على Round Brush: تبويبات من مسار الخط إلى نبذة عن الفرشاة، وتبويب Shape بمصدر الشكل ونمط الإدخال، ولوحة الرسم مع خط تجريبي بالضغط"><br><sub>استوديو الفرشاة: مسار الخط، والتثبيت، والتنعيم الطرفي، والشكل، والحبيبات، والعرض، والمزج الرطب، وديناميكية اللون وغيرها، تُجرَّب على لوحة الرسم.</sub></td>
</tr>
</table>

<br>

## ملفات الفرش

تدخل الفرش من مدير الملفات (فتح بواسطة المرسم) أو من مكتبة الفرش بزر **+ › Add from File**.

| نوع الملف | طريقة القراءة | دعم محرّكات الإضافات |
|---|---|---|
| `.brush` و`.brushset` و`.brushlibrary` | تُقرأ كما هي ويُحفظ كل إعداد فيها؛ وتُحرَّر في استوديو الفرشاة | لا يلزم |
| `.abr` (Photoshop) | تُحوَّل الرؤوس والحبيبات والديناميكية إلى فرش للمرسم | ليس بعد |
| `.gbr` و`.gih` و`.vbr` (GIMP) | تُحوَّل الرؤوس (كل صورة من الأنبوب، وشكل الفرشاة المولَّدة) إلى فرش للمرسم | ليس بعد |
| `.kpp` و`.bundle` (Krita) | تُحوَّل إلى فرش للمرسم | إضافة **Krita brushes**: تُرسم كما ترسمها Krita، ولها استوديو فرشاة خاص بها |
| `.sut` و`.sutg` (Clip Studio Paint) | تُحوَّل إلى فرش للمرسم؛ والحبيبات التي يحفظها مشفَّرة تدخل بصورتها المعاينة | ليس بعد |

<sub>الفرشاة المأخوذة من ملف تطبيق آخر تحفظ شكلها بأقصى ما يسمح به محرّك المرسم؛ ومحرّك الإضافة يرسمها كما يرسمها ذلك التطبيق. والإضافات متوقفة حتى تشغّلها من Prefs › Plugins.</sub>

<br>

## الطبقات والألوان

<table>
<tr>
<td width="50%"><img src="docs/images/layers.jpg" alt="لوحة الطبقات فوق الغسق: سبع طبقات، لكل منها صورتها المصغّرة (النجوم، والصنوبر، والتلال القريبة والبعيدة، والشمس، وتوهّجها، والسماء)، وحروف وضع المزج وصناديق الظهور، ولون الخلفية"><br><sub>طبقات بأوضاع مزج وعتامة وقفل الشفافية وأقنعة قصّ وأقنعة ومجموعات. والطبقات الزائدة عن سعة GPU تُحفظ مضغوطة، فتُفتح الأعمال ذات المئات من الطبقات وتُرسم بسلاسة.</sub></td>
<td width="50%"><img src="docs/images/colour.jpg" alt="لوحة الألوان على تبويب Disc: حلقة تدرّج حول قرص للتشبّع والسطوع، واللون الحالي والسابق، وتبويبات Classic وHarmony وValue وPalettes"><br><sub>اللون: قرص، وكلاسيكي، وتناغم، وقيمة (مع القيمة السداسية)، ولوحات ألوان.</sub></td>
</tr>
</table>

<br>

## التعديلات والتحويل

<table>
<tr>
<td width="50%"><img src="docs/images/adjust.jpg" alt="تعديل الصبغة والتشبّع والسطوع على سماء الغسق: نقل الصبغة إلى 40 بالمئة يحوّل السماء إلى الأزرق في الأعلى والوردي عند الأفق، مع منزلقات الصبغة والتشبّع والسطوع أسفلها"><br><sub>الصبغة والتشبّع والسطوع على طبقة السماء، مباشرة. وكذلك توازن الألوان والمنحنيات وخريطة التدرّج والتمويه والضجيج والحِدّة وBloom وglitch ونصف الطبع والانحراف اللوني والتسييل والاستنساخ، على الطبقة أو مرسومة عليها.</sub></td>
<td width="50%"><img src="docs/images/transform.jpg" alt="التحويل في وضع Warp على طبقة الشمس: شبكة بمقابض أركان فوق الشمس، وشريط أدوات فيه Freeform وUniform وDistort وWarp، ثم Advanced Mesh وFlip Horizontal وFlip Vertical وRotate 45 وFit to Canvas وBilinear وReset"><br><sub>التحويل: حرّ، ومتناسق، وتشويه، والتواء، مع التثبيت. والتحديد: تلقائي، وحر، ومستطيل، وبيضاوي، مع التنعيم.</sub></td>
</tr>
</table>

<br>

## الإجراءات

<p align="center">
  <img src="docs/images/actions.jpg" alt="لوحة الإجراءات على تبويب Canvas فوق الغسق: القص وتغيير الحجم، ومساعد الرسوم المتحركة، ومساعد الصفحات، ودليل الرسم، ونافذة المرجع، ومفاتيحها، وتحرير دليل الرسم، والقلب الأفقي، والقلب الرأسي، ومعلومات اللوحة، تحت تبويبات Add وCanvas وShare وVideo وPrefs وHelp" width="100%">
  <br>
  <sub>الإجراءات: إضافة الملفات والصور والنصوص؛ واللوحة وأدلّتها ومساعداتها؛ والمشاركة بصيغ PNG وJPEG وPSD وPDF وTIFF وGIF وMP4؛ وتسجيل زمني لكل عمل؛ والإعدادات وأوامر الإيماءات.</sub>
</p>

<br>

## الميزات المخططة

المرسم (ProCraft) في نسخة بيتا، على الأجهزة اللوحية العاملة بأندرويد، وعلى سطح المكتب (ويندوز ولينكس)، وعلى الآيباد.

| المجال | الحالة |
|---|---|
| اللوحة: الشريط العلوي، والشريط الجانبي (الحجم، والعتامة، والتعديل، والتراجع، والإعادة)، وملء الشاشة، والإيماءات (القرص بإصبعين، والتدوير، والملاءمة السريعة، والنقر بإصبعين وثلاثة، والمسح للسحب لإزالة الطبقة) | ✅ |
| محرّك الفرش: مصادر الشكل والحبيبات، ومسار الخط، والتثبيت، والتنعيم الطرفي، والعرض والتزجيج، والمزج الرطب، وديناميكية اللون، وضغط القلم وميله؛ والمكتبة واستوديو الفرشاة | ✅ |
| الطبقات: أوضاع المزج، والعتامة، وقفل الشفافية، وأقنعة القصّ، والأقنعة، والمجموعات، والدمج، وطبقة المرجع؛ والأعمال الكبيرة تُحفظ مضغوطة خارج GPU | ✅ |
| اللون: القرص، والكلاسيكي، والتناغم، والقيمة، ولوحات الألوان؛ والسجل؛ والقطّارة؛ والتعبئة بسحب اللون إلى اللوحة | ✅ |
| التعديلات، لكل منها شريط أدواتها، على الطبقة أو مرسومة عليها | ✅ |
| التحديد (تلقائي، وحر، وأشكال، وتنعيم) والتحويل (حرّ، ومتناسق، وتشويه، والتواء، وتثبيت) | ✅ |
| أشكال تُثبَّت نظيفة، وأدلّة رسم ومساعدة في الرسم (ثنائي الأبعاد، وأيزومتري، ومنظور، وتماثل)، ونص | ✅ |
| مساعدا الرسوم المتحركة والصفحات، ونافذة المرجع | ✅ |
| المعرض: الأكوام، وقوالب لوحة جديدة، والاستيراد والمشاركة (PNG، JPEG، PSD، PDF، TIFF، GIF، MP4)، والتسجيل الزمني | 🚧 قارب الانتهاء |
| الرسم ثلاثي الأبعاد: مجسّمات OBJ وUSDZ، ومجموعات الخامات، والرسم على الشبكة، والأضواء والبيئات | 🚧 |
| سطح المكتب: ويندوز ولينكس، بالواجهة نفسها مع فأرة ولوح رسم واختصارات لوحة المفاتيح؛ ومثبّت وAppImage و.deb | 🚧 بيتا |
| الآيباد: التطبيق نفسه بـ SwiftUI فوق المحرّك المشترك، مع تحويم Apple Pencil والضغط على جانبه وتدويره؛ وملف .ipa غير موقَّع للتثبيت الجانبي | 🚧 بيتا |
| الإضافات: ملفات `.procraft-plugin` تُستورد من Prefs › Plugins، وكل إضافة متوقفة حتى تشغّلها وتزول دون أثر عند إيقافها. مرشّحات (أسطر قليلة من WGSL، تحت Adjustments) وWebAssembly معزولة تغيّر سلوك التطبيق، مثل Interface وTouch offset وأدوات ColorDrop. وكيفية كتابة إضافة: [docs/plugins.md](docs/plugins.md) | ✅ |
| المزيد للإضافات: أزرار تغيّر العمل (بعد طلب الإذن أولًا)، ولوحات خاصة بها، ومنتقي لون ترسمه بطريقتها، وأنواع خاصة بها من الأعمال والطبقات، مثل طبقات Vector | ✅ |
| محرّكات فرش في الإضافات: ملفات فرش يرسمها محرّك تطبيق آخر، ترسمها إضافة كما يرسمها ذلك التطبيق، مع استوديو فرشاة خاص بها، مثل فرش Krita (الفرشاة النقطية في Krita) | 🚧 |
| الهواتف: تطبيق خاص بها، ProCraft Pocket (هذا التطبيق للأجهزة اللوحية) | ⬜ |

<sub>✅ يعمل اليوم · 🚧 قيد العمل · ⬜ لم يبدأ · 🚫 غير مخطط له</sub>

<br>

## التركيب على الآيباد

لا تُثبَّت التطبيقات على الآيباد مباشرة من الشبكة، لذلك يُثبَّت تطبيق الآيباد (`procraft-<version>-ipados-unsigned.ipa` من صفحة [الإصدارات](https://github.com/moinstinct1-creator/procraft/releases)) بأداة تثبيت جانبي توقّعه بمعرّف Apple الخاص بك:

* **AltStore** (بحاسوب يعمل بويندوز أو بجهاز Mac): ثبّت AltServer على الحاسوب، ومنه AltStore على الآيباد، ثم في My Apps داخل AltStore اضغط **+** واختر ملف .ipa.
* **SideStore** (دون حاسوب بعد إعداده): ثبّته كما يشرح دليله، ثم في My Apps اضغط **+** واختر ملف .ipa.
* **Sideloadly** (ويندوز أو Mac): وصّل الآيباد، وأسقط ملف .ipa على Sideloadly، وأدخل معرّف Apple، واضغط Start.

في المرة الأولى يطلب iPadOS الوثوق بمعرّف Apple (Settings › General › VPN & Device Management)، ويطلب، من iPadOS 16، تشغيل Developer Mode (Settings › Privacy & Security). وبمعرّف Apple مجاني يعمل التطبيق الموقَّع بهذه الطريقة سبعة أيام قبل أن يلزم تجديده (وAltStore وSideStore يجددانه تلقائيًا ما دام الحاسوب أو التطبيق في المتناول)، ولا يمكن تثبيت أكثر من ثلاثة تطبيقات من هذا النوع في وقت واحد.

<br>

## تعليمات البناء
*أمر Gradle واحد يبني التطبيق كله: يترجم محرّك Rust بـ [cargo-ndk](https://github.com/bbqsrc/cargo-ndk) ويولّد ارتباطات Kotlin.*

* استنسخ هذا المستودع.
* تأكد من وجود مساحة قرص حرة لا تقل عن 6 جيجابايت.
* ادخل مجلّد `android` ونفّذ `./gradlew assembleRelease -Pprocraft.abis=arm64-v8a`، أو افتح ذلك المجلّد في Android Studio واضغط Run.
* تطبيق سطح المكتب: `cargo run --release -p procraft-desktop` من جذر المستودع؛ ومثبّته وحزمه بـ `packaging/windows/package.ps1` (WiX v5) و`packaging/linux/package.sh` (nfpm وappimagetool).
* تطبيق الآيباد، على جهاز Mac مع Xcode وXcodeGen: ينتج `ios/build-ipa.sh` ملف .ipa غير الموقَّع.

الاعتماديات اللازمة للبناء:

<details>
  <summary>الأدوات المطلوبة</summary>

  ```
      rustup, with the aarch64-linux-android and x86_64-linux-android targets
      cargo install cargo-ndk --version "^4" --locked
      Android SDK (API 37) and NDK 29.0.14206865
      JDK 17 or newer
  ```
</details>

يشغّل `cargo test --workspace` اختبارات المحرّك والعارض على سطح المكتب.

| المسار | المحتوى |
|---|---|
| `crates/engine` | المستند، والفرش، وهندسة الخط، وعرض اللوحة (بلا GPU) |
| `crates/gpu` | عارض wgpu: الطبقات، والخطوط، والتركيب، والعرض |
| `crates/core` | ما يشترك فيه التطبيقان فوق العارض: جلسة اللوحة، وكل لمسة وإيماءة، وحالة الأدوات (التعديلات، والتحويل، والتحديد، والقص، وRecolor) وأيّ زر ينهي كلًّا منها، والمعرض، والقوالب، والتدرّجات، والتسجيل الزمني، وملفات مكتبة الفرش، وقائمة الطبقات، والتصدير وأسماء ملفاته، واختصارات لوحة المفاتيح؛ مع ارتباطات UniFFI لتطبيق أندرويد |
| `android` | تطبيق أندرويد (Gradle) |
| `desktop` | تطبيق سطح المكتب (egui) لويندوز ولينكس |
| `ios` | تطبيق الآيباد (SwiftUI فوق `crates/core`) |
| `packaging` | مثبّت تطبيق سطح المكتب لويندوز وحزم لينكس، كما يبنيها سير عمل الإصدار |

*البناء لا يُختبر إلا على ويندوز 11.*

<br>

## الرخصة

[MIT](LICENSE-MIT) أو [Apache-2.0](LICENSE-APACHE)، كما تختار.
