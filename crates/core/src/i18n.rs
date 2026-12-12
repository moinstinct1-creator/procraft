//! The language the interface speaks: the Arabic he approved for a string, or the English the
//! code says where he approved none.
//!
//! The Arabic is the workbook he filled (procraft-arabic-strings.xlsx, sheet Strings), the same one
//! the apps' tables are generated from: a wording change is made there and generated, never here.
//! Arabic is what he asked the app for, so it is the language the app speaks until the settings say
//! English.

use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// Whether the interface speaks Arabic, as the settings last said.
///
/// A test build starts in English: the tests say what the code says, and a test that wants the
/// Arabic sets it. The app itself starts in Arabic, which is what he asked the app for.
static ARABIC: AtomicBool = AtomicBool::new(!cfg!(test));

/// Whether the interface speaks Arabic.
pub fn arabic() -> bool {
    ARABIC.load(Ordering::Relaxed)
}

/// Speaks Arabic ([`true`]) or English ([`false`]) from now on.
pub fn set_arabic(arabic: bool) {
    ARABIC.store(arabic, Ordering::Relaxed);
}

/// `english` in the language the interface speaks: the Arabic the workbook has for it, or the
/// English itself where it has none (a brand's name, a number, a file's).
pub fn spoken(english: &'static str) -> &'static str {
    if !arabic() {
        return english;
    }
    table().get(english).copied().unwrap_or(english)
}

/// Each English string, and the Arabic approved for it.
fn table() -> &'static HashMap<&'static str, &'static str> {
    static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut strings: HashMap<&'static str, &'static str> = HashMap::with_capacity(437);
        strings.insert("1 artwork", "عمل واحد");
        strings.insert("2D Guide visibility", "ظهور دليل ثنائي الأبعاد");
        strings.insert("3D grain", "حبيبات ثلاثية الأبعاد");
        strings.insert("3D material", "خامة ثلاثية الأبعاد");
        strings.insert("3D painting with a finger", "الرسم ثلاثي الأبعاد بالإصبع");
        strings.insert("3D stroke", "خط ثلاثي الأبعاد");
        strings.insert("3D view", "عرض ثلاثي الأبعاد");
        strings.insert("A brush came in without its texture.", "جاءت فرشاة بدون حبيباتها.");
        strings.insert("Open a canvas first.", "افتح لوحة أولًا.");
        strings.insert("Some brushes came in without their texture.", "جاءت بعض الفرش بدون حبيباتها.");
        strings.insert("A combined brush can't take another one. Uncombine it first.", "لا يمكن ضم فرشاة مدمجة إلى أخرى. فُكّ دمجها أولًا.");
        strings.insert("A finger kept still on the canvas clears the layer", "ثبّت إصبعك على اللوحة لإزالة الطبقة");
        strings.insert("A finger kept still on the canvas opens the copy and paste menu", "ثبّت إصبعك على اللوحة لفتح قائمة النسخ واللصق");
        strings.insert("A finger kept still on the canvas opens the quick menu", "ثبّت إصبعك على اللوحة لفتح القائمة السريعة");
        strings.insert("A finger kept still on the canvas picks a colour", "ثبّت إصبعك على اللوحة لتلتقط لونًا");
        strings.insert("A finger kept still picks the layer drawn there", "ثبّت إصبعك على اللوحة لاختيار الطبقة المرسومة هناك");
        strings.insert("A finger on the canvas picks a colour", "ضع إصبعك على اللوحة لتلتقط لونًا");
        strings.insert("A finger opens the copy and paste menu while □ is held down", "اضغط على □ للنسخ واللصق");
        strings.insert("A finger opens the quick menu while □ is held down", "اضغط على □ لفتح القائمة السريعة");
        strings.insert("A finger paints a model; with □ held it turns it", "لرسم المجسم وتدويره، اضغط على □ ");
        strings.insert("A finger picks a colour while □ is held down", "اضغط على □ لاختيار لون");
        strings.insert("A finger picks the layer drawn there while □ is held down", "اضغط  □ لاختيار الطبقة المرسومة");
        strings.insert("A finger touch opens the copy and paste menu", "المس لفتح قائمة النسخ واللصق");
        strings.insert("A finger touch opens the quick menu", "المس لفتح القائمة السريعة");
        strings.insert("A finger touch picks the layer drawn there", "المس حتى تختار الطبقة المرسومة");
        strings.insert("A finger touch shows or hides the interface", "المس لتُظهر الواجهة أو تخفيها");
        strings.insert("A finger touch turns the last stroke into a shape", "المس بإصبعك لتحوّل آخر خط إلى شكل");
        strings.insert("A newer version of this plugin is already imported.", "لهذه الإضافة نسخة أحدث قد سبق استيرادها .");
        strings.insert("A plugin already here takes this one's place.", "ما من إضافة هنا تحلّ محلّ هذه.");
        strings.insert("A plugin's folder can't be reached. Pick the folder again on the plugin's card to keep using it.", "تعذّر الوصول إلى مجلد الإضافة. اختر المجلد مرة أخرى من بطاقة الإضافة لمتابعة استخدامها.");
        strings.insert("Actual size", "الحجم الفعلي");
        strings.insert("Add Text", "إضافة نص");
        strings.insert("Adjust", "تعديل");
        strings.insert("Alpha Lock", "قفل الشفافية");
        strings.insert("Alpha Lock off", "قفل الشفافية مغلق");
        strings.insert("Alpha Lock on", "قفل الشفافية مفعّل");
        strings.insert("Another plugin already holds a setting this one needs.", "تحتكر إضافة أخرى إعدادًا تحتاجه هذه الإضافة.");
        strings.insert("Apple Chancery", "Apple Chancery");
        strings.insert("Apply Brush", "تطبيق الفرشاة");
        strings.insert("Arial Narrow", "Arial Narrow");
        strings.insert("As it came", "كما جاءت");
        strings.insert("Automatic Full Screen", "ملء الشاشة التلقائي");
        strings.insert("Automatic Selection", "تحديد تلقائي");
        strings.insert("Base Layer", "الطبقة الأساسية");
        strings.insert("Bigger by 1%", "أكبر بنسبة 1٪");
        strings.insert("Bigger by 10%", "أكبر بنسبة 10٪");
        strings.insert("Bigger by 5%", "أكبر بنسبة 5٪");
        strings.insert("Black", "أسود");
        strings.insert("Bloom", "توهج");
        strings.insert("Brush size", "حجم الفرشاة");
        strings.insert("By 10%", "بنسبة 10٪");
        strings.insert("By 5%", "بنسبة 5٪");
        strings.insert("Can't run: its files don't hold up.", "لا يمكن تشغيلها : ملفاتها تالفة.");
        strings.insert("Carrois Gothic SC", "Carrois Gothic SC");
        strings.insert("Chalkboard SE", "Chalkboard SE");
        strings.insert("Chromatic Aberration", "انحراف لوني");
        strings.insert("Clear Layer", "مسح الطبقة");
        strings.insert("Clear layer", "مسح الطبقة");
        strings.insert("Clear the layer", "مسح الطبقة");
        strings.insert("Clears the layer", "يمسح الطبقة");
        strings.insert("Clipboard", "الحافظة");
        strings.insert("Clipping Mask", "قناع قص");
        strings.insert("Clone", "استنساخ");
        strings.insert("Close what is open, or set the canvas upright", "إغلاق ما هو مفتوح، أو تعديل اللوحة");
        strings.insert("Color Balance", "توازن الألوان");
        strings.insert("ColorDrop gap closing", "إغلاق فجوات مفلت الألوان");
        strings.insert("Colours", "الألوان");
        strings.insert("Combine Down", "دمج لأسفل");
        strings.insert("Comic Neue", "Comic Neue");
        strings.insert("Comic Sans MS", "Comic Sans MS");
        strings.insert("Coming Soon", "Coming Soon");
        strings.insert("Copy the canvas", "نسخ اللوحة");
        strings.insert("Copy the layer", "نسخ الطبقة");
        strings.insert("Courier New", "Courier New");
        strings.insert("Crop canvas", "قص اللوحة");
        strings.insert("Crystals", "بلورات");
        strings.insert("Curves", "المنحنيات");
        strings.insert("Customize QuickMenu", "تخصيص القائمة السريعة");
        strings.insert("Customize QuickShape", "تخصيص الشكل السريع");
        strings.insert("Customize assisted drawing", "تخصيص الرسم بمساعدة");
        strings.insert("Customize clear layer", "تخصيص مسح الطبقة");
        strings.insert("Customize copy & paste", "تخصيص النسخ واللصق");
        strings.insert("Customize erase", "تخصيص المحو");
        strings.insert("Customize eyedropper", "تخصيص القطّارة");
        strings.insert("Customize full screen", "تخصيص ملء الشاشة");
        strings.insert("Customize hover", "تخصيص التحويم");
        strings.insert("Customize layer select", "تخصيص اختيار الطبقة");
        strings.insert("Customize smudge", "تخصيص التلطيخ");
        strings.insert("Cut the layer", "قص الطبقة");
        strings.insert("Cutive Mono", "Cutive Mono");
        strings.insert("Dancing Script", "Dancing Script");
        strings.insert("Dark Gray", "رمادي داكن");
        strings.insert("DejaVu Sans", "DejaVu Sans");
        strings.insert("DejaVu Sans Condensed", "DejaVu Sans Condensed");
        strings.insert("DejaVu Sans Mono", "DejaVu Sans Mono");
        strings.insert("DejaVu Serif", "DejaVu Serif");
        strings.insert("Delete layer", "حذف الطبقة");
        strings.insert("Delete strokes", "حذف الخطوط");
        strings.insert("Deselect", "إلغاء التحديد");
        strings.insert("Disable undo and redo gestures", "تعطيل إيماءات التراجع والإعادة");
        strings.insert("Draw and hold", "الرسم والثبات");
        strings.insert("Drawing Assist", "مساعدة الرسم");
        strings.insert("Drawing Assist off", "مساعدة الرسم مغلقة");
        strings.insert("Drawing Assist on", "مساعدة الرسم مفعّلة");
        strings.insert("Droid Sans Mono", "Droid Sans Mono");
        strings.insert("Duplicate layer", "تكرار الطبقة");
        strings.insert("Duplicate the layer", "تكرار الطبقة");
        strings.insert("Edge", "حافة");
        strings.insert("Edit Text", "تعديل النص");
        strings.insert("Erase stroke", "محو خط");
        strings.insert("Expand", "توسيع");
        strings.insert("Eyedropper", "القطّارة");
        strings.insert("Eyedropper picks from layer", "القطّارة تلتقط من الطبقة");
        strings.insert("Eyedropper: the next touch picks a colour", "القطّارة: اللمسة التالية تلتقط لونًا");
        strings.insert("Files", "الملفات");
        strings.insert("Fill Layer", "طبقة تعبئة");
        strings.insert("Fill layer", "تعبئة الطبقة");
        strings.insert("Filter Settings", "إعدادات المرشح");
        strings.insert("Filter stroke", "خط مرشح");
        strings.insert("Finger strokes erase", "خطوط الإصبع تمحو");
        strings.insert("Finger strokes erase while □ is held down", "خطوط الإصبع تمحو أثناء الضغط على □");
        strings.insert("Finger strokes follow the drawing guide", "خطوط الإصبع تتبع دليل الرسم");
        strings.insert("Finger strokes follow the guide while □ is held down", "خطوط الإصبع تتبع الدليل أثناء الضغط على □");
        strings.insert("Finger strokes smudge", "خطوط الإصبع تلطّخ");
        strings.insert("Finger strokes smudge while □ is held down", "خطوط الإصبع تلطّخ أثناء الضغط على □");
        strings.insert("Fit canvas", "ملاءمة اللوحة");
        strings.insert("Fit the canvas", "ملاءمة اللوحة");
        strings.insert("Flatten", "تسوية");
        strings.insert("Flip horizontally", "قلب أفقي");
        strings.insert("Flip vertically", "قلب رأسي");
        strings.insert("Four fingers tapped clear the layer", "نقر أربعة أصابع يمسح الطبقة");
        strings.insert("Four fingers tapped open or close the quick menu", "نقر أربعة أصابع يفتح القائمة السريعة أو يغلقها");
        strings.insert("Four fingers tapped open the copy and paste menu", "نقر أربعة أصابع يفتح قائمة النسخ واللصق");
        strings.insert("Four fingers tapped show or hide the interface", "نقر أربعة أصابع يُظهر الواجهة أو يخفيها");
        strings.insert("Four fingers tapped turn the last stroke into a shape", "نقر أربعة أصابع يحوّل آخر خط إلى شكل");
        strings.insert("Four-finger tap", "نقر بأربعة أصابع");
        strings.insert("Frame", "إطار");
        strings.insert("Full Screen", "ملء الشاشة");
        strings.insert("Full screen", "ملء الشاشة");
        strings.insert("Full screen, or back to a window", "ملء الشاشة، أو الرجوع إلى نافذة");
        strings.insert("Gaussian Blur", "تمويه غاوسي");
        strings.insert("General", "عام");
        strings.insert("Glitch", "تشويش");
        strings.insert("Gradient Map", "خريطة تدرّج");
        strings.insert("Gray", "رمادي");
        strings.insert("Green Cyan", "أخضر سماوي");
        strings.insert("Grey view, to check values", "عرض رمادي لفحص القيم");
        strings.insert("Halftone", "تنقيط نصفي");
        strings.insert("Helvetica Neue", "Helvetica Neue");
        strings.insert("Hide Texture Set", "إخفاء مجموعة الخامات");
        strings.insert("Hide layer", "إخفاء الطبقة");
        strings.insert("Hide or show the interface", "إخفاء الواجهة أو إظهارها");
        strings.insert("Hue, Saturation, Brightness", "درجة اللون والتشبع والسطوع");
        strings.insert("Interface size", "حجم الواجهة");
        strings.insert("Invert", "عكس");
        strings.insert("Isometric Guide visibility", "ظهور دليل متساوي المسافة");
        strings.insert("It can change your artwork when you tap one of its actions: add layers, name and mark them, set how they show and paint on them, one step undo takes back.", "يمكنها تغيير عملك عند الضغط على أحد إجراءاتها: إضافة طبقات وتسميتها ووسمها، وضبط ظهورها والرسم عليها، في خطوة واحدة يتراجع عنها التراجع.");
        strings.insert("It can read and change the settings of brushes it draws, in a studio of its own.", "يمكنها قراءة إعدادات الفرش التي ترسمها وتغييرها، في معرضها.");
        strings.insert("It can read and set the brush's colour, size, opacity and Shape angle, read your recent colours and brushes, and choose a brush.", "يمكنها قراءة لون الفرشاة وحجمها وعتامتها وزاوية الشكل وضبطها، وقراءة ألوانك وفرشك الأخيرة، واختيار فرشاة.");
        strings.insert("It can read your artwork: its size, its layers and their pixels.", "يمكنها قراءة عملك: حجمه وطبقاته وعنصوراته.");
        strings.insert("It can show a panel of its own when you tap one of its actions.", "يمكنها عرض لوحتها عند الضغط على أحد إجراءاتها.");
        strings.insert("It can show a short message.", "يمكنها عرض رسالة قصيرة.");
        strings.insert("It can turn the canvas on the screen when you tap one of its actions.", "يمكنها تدوير اللوحة على الشاشة عند الضغط على أحد إجراءاتها.");
        strings.insert("It crashed. It may crash again if you open it now. Share the log so the problem can be found.", "تعطّل. قد يتعطّل مرة أخرى إذا فتحته الآن. شارك السجل حتى يُعثر على المشكلة.");
        strings.insert("It may close again if you open it now. Share the log so the problem can be found.", "قد يُغلق مرة أخرى إذا فتحته الآن. شارك السجل حتى يُعثر على المشكلة.");
        strings.insert("Lasso fill", "تعبئة باللاسو");
        strings.insert("Layer Select", "اختيار الطبقة");
        strings.insert("Layer opacity", "عتامة الطبقة");
        strings.insert("Layer visibility", "ظهور الطبقة");
        strings.insert("Leaving without saving loses the changes made since it was last saved.", "الخروج بلا حفظ يفقد التغييرات منذ آخر حفظ.");
        strings.insert("Leaving without saving loses this artwork.", "الخروج بلا حفظ يفقد هذا العمل.");
        strings.insert("Liberation Mono", "Liberation Mono");
        strings.insert("Liberation Sans", "Liberation Sans");
        strings.insert("Liberation Sans Narrow", "Liberation Sans Narrow");
        strings.insert("Liberation Serif", "Liberation Serif");
        strings.insert("Light Gray", "رمادي فاتح");
        strings.insert("Lock Layer Group", "قفل مجموعة الطبقات");
        strings.insert("Lock Texture Set", "قفل مجموعة الخامات");
        strings.insert("Lock layer", "قفل الطبقة");
        strings.insert("Magenta Pink", "أرجواني وردي");
        strings.insert("Mask", "قناع");
        strings.insert("Merge Down", "دمج لأسفل");
        strings.insert("Merge Mask", "دمج القناع");
        strings.insert("Merge down", "دمج لأسفل");
        strings.insert("Motion Blur", "تمويه حركي");
        strings.insert("Move strokes", "تحريك الخطوط");
        strings.insert("Move the canvas with one finger", "تحريك اللوحة بإصبع واحد");
        strings.insert("Next frame", "الإطار التالي");
        strings.insert("No Action", "بلا إجراء");
        strings.insert("No keys", "بلا مفاتيح");
        strings.insert("Noise", "ضجيج");
        strings.insert("Not enough storage", "المساحة ليست كافية");
        strings.insert("Not enough storage: free some space to keep saving", "المساحة ليست كافية: فرّغ بعض المساحة لمتابعة الحفظ");
        strings.insert("Nothing is selected on this layer", "لم يُحدَّد شيء على هذه الطبقة");
        strings.insert("Noto Sans", "Noto Sans");
        strings.insert("Noto Serif", "Noto Serif");
        strings.insert("Now", "الآن");
        strings.insert("One finger drags the canvas instead of painting; the pen still paints", "إصبع واحد يسحب اللوحة بدل الرسم؛ والقلم لا يزال يرسم");
        strings.insert("One finger paints as the pen does", "إصبع واحد يرسم كما يرسم القلم");
        strings.insert("Onion skin", "قشرة البصل");
        strings.insert("Open Adjustments", "فتح التعديلات");
        strings.insert("Open Color panel", "فتح لوحة الألوان");
        strings.insert("Open Layers panel", "فتح لوحة الطبقات");
        strings.insert("Open or import", "فتح أو استيراد");
        strings.insert("Opens or closes the eyedropper", "يفتح القطّارة أو يغلقها");
        strings.insert("Opens or closes the quick menu", "يفتح القائمة السريعة أو يغلقها");
        strings.insert("Opens the copy and paste menu", "يفتح قائمة النسخ واللصق");
        strings.insert("Opens the eyedropper", "يفتح القطّارة");
        strings.insert("Opens the quick menu", "يفتح القائمة السريعة");
        strings.insert("Orange", "برتقالي");
        strings.insert("Overlapping UV Coordinates", "إحداثيات فوق بنفسجية متداخلة");
        strings.insert("Page", "صفحة");
        strings.insert("Paint stroke", "خط رسم");
        strings.insert("Painting with a finger", "الرسم بالإصبع");
        strings.insert("Palette from image", "لوحة ألوان من صورة");
        strings.insert("Pan", "تحريك العرض");
        strings.insert("Pan down", "تحريك العرض لأسفل");
        strings.insert("Pan left", "تحريك العرض لليسار");
        strings.insert("Pan right", "تحريك العرض لليمين");
        strings.insert("Pan up", "تحريك العرض لأعلى");
        strings.insert("Panels", "اللوحات");
        strings.insert("Paper", "ورق");
        strings.insert("Paste into masks", "اللصق داخل الأقنعة");
        strings.insert("Pausing at the end of a stroke turns it into a shape", "التوقف عند نهاية الخط يحوّله إلى شكل");
        strings.insert("Pen", "القلم");
        strings.insert("Pen strokes erase", "خطوط القلم تمحو");
        strings.insert("Pen strokes erase while the pen button is held down", "خطوط القلم تمحو أثناء الضغط على زر القلم");
        strings.insert("Pen strokes erase while the second pen button is held down", "خطوط القلم تمحو أثناء الضغط على الزر الثاني للقلم");
        strings.insert("Pen strokes erase while □ is held down", "خطوط القلم تمحو أثناء الضغط على □");
        strings.insert("Pen strokes follow the drawing guide", "خطوط القلم تتبع دليل الرسم");
        strings.insert("Pen strokes follow the guide while □ is held down", "خطوط القلم تتبع الدليل أثناء الضغط على □");
        strings.insert("Pen strokes smudge", "خطوط القلم تلطّخ");
        strings.insert("Pen strokes smudge while □ is held down", "خطوط القلم تلطّخ أثناء الضغط على □");
        strings.insert("Perspective Blur", "تمويه منظوري");
        strings.insert("Perspective Guide visibility", "ظهور دليل المنظور");
        strings.insert("Perspective guide on or off", "تشغيل دليل المنظور أو إيقافه");
        strings.insert("Picks the layer drawn under the pen", "يختار الطبقة المرسومة تحت القلم");
        strings.insert("Pinch", "ضمّ الإصبعين");
        strings.insert("Pink", "وردي");
        strings.insert("Pink Red", "وردي محمر");
        strings.insert("Plugin", "إضافة");
        strings.insert("Press the new keys. Escape goes back.", "اضغط المفاتيح الجديدة. وEscape يرجع.");
        strings.insert("Previous brush", "الفرشاة السابقة");
        strings.insert("Previous color", "اللون السابق");
        strings.insert("Previous frame", "الإطار السابق");
        strings.insert("ProCraft closed while opening this artwork", "أُغلق ProCraft أثناء فتح هذا العمل");
        strings.insert("Purple", "بنفسجي");
        strings.insert("Push", "دفع");
        strings.insert("QuickShape", "التشكيل السريع");
        strings.insert("QuickShape stroke", "خط التشكيل السريع");
        strings.insert("R and drag", "R مع السحب");
        strings.insert("Rasterize", "تحويل إلى نقطية");
        strings.insert("Rasterize the layer to transform it", "حوّل الطبقة إلى نقطية لتحويلها");
        strings.insert("Rasterize the text to transform it", "حوّل النص إلى نقطي لتحويله");
        strings.insert("Recolor", "إعادة تلوين");
        strings.insert("Recolour", "إعادة تلوين");
        strings.insert("Reconstruct", "إعادة بناء");
        strings.insert("Recovered Artworks", "أعمال مستعادة");
        strings.insert("Red Orange", "أحمر برتقالي");
        strings.insert("Redraw layer", "إعادة رسم الطبقة");
        strings.insert("Repeating Textures", "خامات متكررة");
        strings.insert("Restyle strokes", "إعادة تنسيق الخطوط");
        strings.insert("Roboto Condensed", "Roboto Condensed");
        strings.insert("Rolling the pen's barrel turns Liquify's twirl", "لفّ أسطوانة القلم يدوّر لفّ التسييل");
        strings.insert("Rotate with pinch zoom", "التدوير مع التكبير بإصبعين");
        strings.insert("Rubbing three fingers back and forth clears the layer", "فرك ثلاثة أصابع ذهابًا وإيابًا يمسح الطبقة");
        strings.insert("Sans Serif", "Sans Serif");
        strings.insert("Sans Serif Condensed", "Sans Serif Condensed");
        strings.insert("Save as", "حفظ باسم");
        strings.insert("Scrub", "الفرك");
        strings.insert("Segoe Script", "Segoe Script");
        strings.insert("Segoe UI", "Segoe UI");
        strings.insert("Select brush", "اختيار الفرشاة");
        strings.insert("Select layer contents", "تحديد محتوى الطبقة");
        strings.insert("Selection tool", "أداة التحديد");
        strings.insert("Serif Monospace", "Serif Monospace");
        strings.insert("Shape angle, not canvas rotation. Applies when you release the slider. Round tips may look unchanged.", "زاوية الشكل، لا دوران اللوحة. تُطبّق عند إفلات المنزلق. وقد تبدو الأطراف المستديرة بلا تغيير.");
        strings.insert("Sharpen", "زيادة الحدّة");
        strings.insert("Shortcuts", "الاختصارات");
        strings.insert("Show Texture Set", "إظهار مجموعة الخامات");
        strings.insert("Show layer", "إظهار الطبقة");
        strings.insert("Shows or hides the interface", "يُظهر الواجهة أو يخفيها");
        strings.insert("Single touch move", "تحريك بلمسة واحدة");
        strings.insert("Single touch zoom", "تكبير بلمسة واحدة");
        strings.insert("Sky Blue", "أزرق سماوي");
        strings.insert("Small Caps", "Small Caps");
        strings.insert("Smaller by 1%", "أصغر بنسبة 1٪");
        strings.insert("Smaller by 10%", "أصغر بنسبة 10٪");
        strings.insert("Smaller by 5%", "أصغر بنسبة 5٪");
        strings.insert("Smaller or bigger by 1%", "أصغر أو أكبر بنسبة 1٪");
        strings.insert("Smooth strokes", "تنعيم الخطوط");
        strings.insert("Smudge stroke", "خط تلطيخ");
        strings.insert("Snell Roundhand", "Snell Roundhand");
        strings.insert("Solo visibility", "العرض المنفرد");
        strings.insert("Solo visibility off", "العرض المنفرد مغلق");
        strings.insert("Solo visibility on", "العرض المنفرد مفعّل");
        strings.insert("Square", "مربع");
        strings.insert("Step", "الخطوة");
        strings.insert("Stopped: what it was doing was cancelled.", "توقفت: أُلغي ما كانت تفعله.");
        strings.insert("Swap the colours", "تبديل اللونين");
        strings.insert("Switched off: it asked for too much memory.", "أُوقفت: طلبت ذاكرة أكبر من المتاح.");
        strings.insert("Switched off: it can't run on this device.", "أُوقفت: لا يمكنها العمل على هذا الجهاز.");
        strings.insert("Switched off: it crashed.", "أُوقفت: تعطّلت.");
        strings.insert("Switched off: it gave an answer that makes no sense.", "أُوقفت: أعطت نتيجة غير مفهومة.");
        strings.insert("Switched off: it stopped the graphics driver.", "أُوقفت: أوقفت مشغّل الرسوميات.");
        strings.insert("Switched off: it took too long.", "أُوقفت: استغرقت وقتًا طويلًا.");
        strings.insert("Symmetry Guide visibility", "ظهور دليل التناظر");
        strings.insert("Tap □", "اضغط □");
        strings.insert("Text editing", "تحرير النص");
        strings.insert("The canvas couldn't be cropped, most likely for lack of graphics memory. Nothing was changed.", "تعذّر قص اللوحة، على الأرجح لنقص ذاكرة الرسوميات. لم يتغيّر شيء.");
        strings.insert("The canvas isn't ready for a filter yet.", "اللوحة ليست جاهزة لمرشح بعد.");
        strings.insert("The graphics stopped working. Go back to the gallery and open the artwork again: it comes back as last saved.", "توقفت الرسوميات عن العمل. ارجع إلى المعرض وافتح العمل مرة أخرى: سيعود كما كان عند آخر حفظ.");
        strings.insert("The interface steps aside while you paint", "تتنحى الواجهة جانبًا أثناء الرسم");
        strings.insert("The modify button □, as long as it is held", "زر التعديل □ ما دام مضغوطًا");
        strings.insert("The pen opens the copy and paste menu while □ is held down", "القلم يفتح قائمة النسخ واللصق أثناء الضغط على □");
        strings.insert("The pen opens the quick menu while □ is held down", "القلم يفتح القائمة السريعة أثناء الضغط على □");
        strings.insert("The pen picks a colour while □ is held down", "القلم يلتقط لونًا أثناء الضغط على □");
        strings.insert("The pen picks the layer drawn there while □ is held down", "القلم يختار الطبقة المرسومة هناك أثناء الضغط على □");
        strings.insert("The plugins' order couldn't be saved.", "تعذّر حفظ ترتيب الإضافات.");
        strings.insert("The time-lapse couldn't be kept. The disk may be full: replay and export leave out what wasn't kept.", "تعذّر حفظ التصوير المتتابع. قد يكون القرص ممتلئًا: الإعادة والتصدير يستبعدان ما لم يُحفظ.");
        strings.insert("There are no shortcuts to change.", "لا توجد اختصارات يمكن تغييرها.");
        strings.insert("There isn't enough graphics memory to smudge on this canvas.", "لا توجد ذاكرة رسوميات كافية للتلطيخ على هذه اللوحة.");
        strings.insert("This artwork couldn't be saved", "تعذّر حفظ هذا العمل");
        strings.insert("This artwork couldn't be saved.", "تعذّر حفظ هذا العمل.");
        strings.insert("This fill is too big for a plugin: it stays as it is.", "هذه التعبئة أكبر من أن تتولاها إضافة: ستبقى كما هي.");
        strings.insert("This filter takes too long on a canvas this big.", "هذا المرشح يستغرق وقتًا طويلًا على لوحة بهذا الحجم.");
        strings.insert("This filter's code can't run in ProCraft.", "شفرة هذا المرشح لا تعمل في ProCraft.");
        strings.insert("This filter's files don't hold up.", "ملفات هذا المرشح غير سليمة.");
        strings.insert("This group is empty", "هذه المجموعة فارغة");
        strings.insert("This isn't a ProCraft plugin.", "هذه ليست إضافة ProCraft.");
        strings.insert("This layer is empty", "هذه الطبقة فارغة");
        strings.insert("Trim to drawing", "اقتصر على الرسم");
        strings.insert("This plugin adds a filter to Adjustments, which changes only the layer you use it on.", "تضيف هذه الإضافة مرشحًا إلى التعديلات، وهو لا يغيّر إلا الطبقة التي تطبّقه عليها.");
        strings.insert("This plugin adds filters to Adjustments, which change only the layer you use them on.", "تضيف هذه الإضافة فلاتر إلى التعديلات، وهي لا تغيّر إلا الطبقة التي تطبّقها عليها.");
        strings.insert("This plugin asks for permissions ProCraft doesn't give.", "هذه الإضافة تطلب صلاحيات لا يمنحها ProCraft.");
        strings.insert("This plugin can act on your artwork each time you add a layer.", "يمكن لهذه الإضافة أن تعمل على عملك في كل مرة تضيف طبقة.");
        strings.insert("This plugin can act on your artwork each time you finish a stroke.", "يمكن لهذه الإضافة أن تعمل على عملك في كل مرة تنهي خطًا.");
        strings.insert("This plugin can add kinds of layer whose strokes it keeps, and draw them again.", "يمكن لهذه الإضافة أن تضيف أنواعًا من الطبقات تحتفظ بخطوطها، وترسمها مرة أخرى.");
        strings.insert("This plugin can bring artworks from a folder you pick into your gallery.", "يمكن لهذه الإضافة أن تجلب أعمالًا من مجلد تختاره إلى معرضك.");
        strings.insert("This plugin can change how hard your strokes press, a finger's too.", "يمكن لهذه الإضافة أن تغيّر قوة ضغط خطوطك، وضغط الإصبع أيضًا.");
        strings.insert("This plugin can change how many parts radial symmetry makes.", "يمكن لهذه الإضافة أن تغيّر عدد الأجزاء التي يصنعها التناظر الشعاعي.");
        strings.insert("This plugin can change how the canvas looks on the screen, never the artwork.", "يمكن لهذه الإضافة أن تغيّر شكل اللوحة على الشاشة، لا العمل أبدًا.");
        strings.insert("This plugin can change how the colour panel's Classic picker looks.", "يمكن لهذه الإضافة أن تغيّر شكل الملتقط التليدي في لوحة الألوان.");
        strings.insert("This plugin can change how the colour panel's sliders and swatch work.", "يمكن لهذه الإضافة أن تغيّر طريقة عمل منزلقات لوحة الألوان وعيّنة اللون.");
        strings.insert("This plugin can change how the side bar's sliders look.", "يمكن لهذه الإضافة أن تغيّر شكل منزلقات الشريط الجانبي.");
        strings.insert("This plugin can change the interface's colours.", "يمكن لهذه الإضافة أن تغيّر ألوان الواجهة.");
        strings.insert("This plugin can change the opacity of all the layers you've picked at once.", "يمكن لهذه الإضافة أن تغيّر عتامة كل الطبقات التي حددتها معًا.");
        strings.insert("This plugin can change what your keyboard's keys do.", "يمكن لهذه الإضافة أن تغيّر وظائف مفاتيح لوحة المفاتيح.");
        strings.insert("This plugin can change where your strokes land.", "يمكن لهذه الإضافة أن تغيّر موضع وصول خطوطك.");
        strings.insert("This plugin can dim the layers but the one you're on, on the screen alone.", "يمكن لهذه الإضافة أن تخفت الطبقات عدا التي عليها، على الشاشة فقط.");
        strings.insert("This plugin can draw frames between your animation's frames.", "يمكن لهذه الإضافة أن ترسم إطارات بين إطارات رسومك المتحركة.");
        strings.insert("This plugin can draw the brush library's sample strokes in another colour.", "يمكن لهذه الإضافة أن ترسم خطوط العيّنة في مكتبة الفرش بلون آخر.");
        strings.insert("This plugin can draw the colour panel's Classic picker its own way.", "يمكن لهذه الإضافة أن ترسم الملتقط التليدي في لوحة الألوان بطريقتها.");
        strings.insert("This plugin can give the canvas a paper that your strokes and its background show.", "يمكن لهذه الإضافة أن تمنح اللوحة ورقًا يظهر في خطوطك وخلفيتها.");
        strings.insert("This plugin can hide the notice undo and redo show.", "يمكن لهذه الإضافة أن تخفي الإشعار الذي يعرضه التراجع والإعادة.");
        strings.insert("This plugin can hide the notices shown when something is done.", "يمكن لهذه الإضافة أن تخفي الإشعارات التي تظهر عند إتمام شيء.");
        strings.insert("This plugin can keep a copy of each artwork you save in a folder you pick.", "يمكن لهذه الإضافة أن تحفظ نسخة من كل عمل تحفظه في مجلد تختاره.");
        strings.insert("This plugin can keep panels open while you paint.", "يمكن لهذه الإضافة أن تُبقي اللوحات مفتوحة أثناء الرسم.");
        strings.insert("This plugin can keep the interface clear of the status bar and the camera.", "يمكن لهذه الإضافة أن تُبعد الواجهة عن شريط الحالة والقُمرة.");
        strings.insert("This plugin can keep two-finger gestures from turning the canvas.", "يمكن لهذه الإضافة أن تمنع إيماءات الإصبعين من تدوير اللوحة.");
        strings.insert("This plugin can let more than one Reference window be open.", "يمكن لهذه الإضافة أن تسمح بفتح أكثر من نافذة مرجع.");
        strings.insert("This plugin can let panels float in windows of their own.", "يمكن لهذه الإضافة أن تتيح لللوحات الطفو في نوافذ خاصة بها.");
        strings.insert("This plugin can make ColorDrop fill by every layer you see.", "يمكن لهذه الإضافة أن تجعل مفلت الألوان يعبّئ حسب كل طبقة تراها.");
        strings.insert("This plugin can make QuickShape snap strokes to curves.", "يمكن لهذه الإضافة أن تجعل التشكيل السريع يطبق الخطوط على المنحنيات.");
        strings.insert("This plugin can make parts of the interface bigger or smaller.", "يمكن لهذه الإضافة أن تجعل أجزاء من الواجهة أكبر أو أصغر.");
        strings.insert("This plugin can make the eyedropper read the current layer alone.", "يمكن لهذه الإضافة أن تجعل القطّارة تقرأ الطبقة الحالية وحدها.");
        strings.insert("This plugin can make the interface bigger or smaller.", "يمكن لهذه الإضافة أن تجعل الواجهة أكبر أو أصغر.");
        strings.insert("This plugin can make your strokes fill what they go round.", "يمكن لهذه الإضافة أن تجعل خطوطك تعبّئ ما تلتف حوله.");
        strings.insert("This plugin can play a sound as you draw.", "يمكن لهذه الإضافة أن تشغّل صوتًا أثناء الرسم.");
        strings.insert("This plugin can put the time-lapse videos you export in a folder you pick.", "يمكن لهذه الإضافة أن تضع متلاحقهات التصوير المتتابع التي تصدّرها في مجلد تختاره.");
        strings.insert("This plugin can put what you paste into the current mask.", "يمكن لهذه الإضافة أن تضع ما تلصقه في القناع الحالي.");
        strings.insert("This plugin can read brush files and draw their brushes its own way.", "يمكن لهذه الإضافة أن تقرأ ملفات الفرش وترسم فرشها بطريقتها.");
        strings.insert("This plugin can set a brush's settings at random in the brush studio.", "يمكن لهذه الإضافة أن تضبط إعدادات فرشاة عشوائيًا في معرض الفرش.");
        strings.insert("This plugin can show a colour on the rows of layers it has marked.", "يمكن لهذه الإضافة أن تعرض لونًا على صفوف الطبقات التي وسمتها.");
        strings.insert("This plugin can show a picture you pick round the canvas.", "يمكن لهذه الإضافة أن تعرض صورة تختارها حول اللوحة.");
        strings.insert("This plugin can show the floating colour window with its picker alone.", "يمكن لهذه الإضافة أن تعرض نافذة الألوان العائمة بالملتقط وحده.");
        strings.insert("This plugin can snap, fold and dock the floating panels.", "يمكن لهذه الإضافة أن تنطبق اللوحات العائمة وتطويها وترسيها.");
        strings.insert("This plugin can take parts out of a ColorDrop fill.", "يمكن لهذه الإضافة أن تستبعد أجزاء من تعبئة إفلات الألوان.");
        strings.insert("This plugin comes with a set of brushes, added to your brush library when you turn it on.", "تأتي هذه الإضافة مع مجموعة فرش تُضاف إلى مكتبة فرشك عند تشغيلها.");
        strings.insert("This plugin couldn't be saved.", "تعذّر حفظ هذه الإضافة.");
        strings.insert("This plugin describes itself wrongly.", "هذه الإضافة تصف نفسها وصفًا خاطئًا.");
        strings.insert("This plugin file is damaged.", "ملف هذه الإضافة تالف.");
        strings.insert("This plugin file isn't safe to open.", "ملف هذه الإضافة غير آمن للفتح.");
        strings.insert("This plugin is too big to import.", "هذه الإضافة أكبر من أن تُستورد.");
        strings.insert("This plugin isn't for ProCraft.", "هذه الإضافة ليست من إضافات ProCraft.");
        strings.insert("This plugin needs a newer ProCraft.", "هذه الإضافة تحتاج نسخة أحدث من ProCraft.");
        strings.insert("This plugin's brushes can't be read.", "تعذّرت قراءة فرش هذه الإضافة.");
        strings.insert("This plugin's code can't run in ProCraft.", "شفرة هذه الإضافة لا تعمل في ProCraft.");
        strings.insert("This plugin's files don't match its list.", "ملفات هذه الإضافة لا تطابق قائمتها.");
        strings.insert("Three fingers dragged up and down change the brush's size, across its opacity, flow or softness", "سحب ثلاثة أصابع لأعلى وأسفل يغيّر حجم الفرشاة، وإلى الجانبين عتامتها أو تدفقها أو نعومتها");
        strings.insert("Three fingers for size and opacity", "ثلاثة أصابع للحجم والعتامة");
        strings.insert("Three fingers swiped down clear the layer", "سحب ثلاثة أصابع لأسفل يمسح الطبقة");
        strings.insert("Three fingers swiped down open the copy and paste menu", "سحب ثلاثة أصابع لأسفل يفتح قائمة النسخ واللصق");
        strings.insert("Three fingers swiped down open the quick menu", "سحب ثلاثة أصابع لأسفل يفتح القائمة السريعة");
        strings.insert("Three fingers swiped down show or hide the interface", "سحب ثلاثة أصابع لأسفل يُظهر الواجهة أو يخفيها");
        strings.insert("Three fingers swiped down turn the last stroke into a shape", "سحب ثلاثة أصابع لأسفل يحوّل آخر خط إلى شكل");
        strings.insert("Three-finger swipe", "سحب بثلاثة أصابع");
        strings.insert("Times New Roman", "Times New Roman");
        strings.insert("Toggle visibility", "تبديل الظهور");
        strings.insert("Tools", "الأدوات");
        strings.insert("Touch", "اللمس");
        strings.insert("Touch and hold", "اللمس والثبات");
        strings.insert("Transform tool", "أداة التحويل");
        strings.insert("Transforming: move it a pixel", "أثناء التحويل: حرّكه عنصورةًا");
        strings.insert("Transforming: move it down", "أثناء التحويل: حرّكه لأسفل");
        strings.insert("Transforming: move it left", "أثناء التحويل: حرّكه لليسار");
        strings.insert("Transforming: move it right", "أثناء التحويل: حرّكه لليمين");
        strings.insert("Transforming: move it up", "أثناء التحويل: حرّكه لأعلى");
        strings.insert("Turn Liquify with the pen", "تدوير التسييل بالقلم");
        strings.insert("Turn it back a step", "إرجاعه خطوة");
        strings.insert("Turn the canvas (with Shift, in 15° steps)", "تدوير اللوحة (مع Shift، بخطوات 15°)");
        strings.insert("Turn the canvas 15° (with Shift, back)", "تدوير اللوحة 15° (مع Shift، بالعكس)");
        strings.insert("Turn the canvas a step", "تدوير اللوحة خطوة");
        strings.insert("Turns drawing assist on or off for this layer", "يشغّل مساعدة الرسم لهذه الطبقة أو يوقفها");
        strings.insert("Turns the last stroke into a shape", "يحوّل آخر خط إلى شكل");
        strings.insert("Twirl Left", "لفّ لليسار");
        strings.insert("Twirl Right", "لفّ لليمين");
        strings.insert("Two fingers turn the canvas as they zoom it", "إصبعان يدوّران اللوحة أثناء تكبيرها");
        strings.insert("Two- and three-finger taps leave the history alone", "نقرات الإصبعين والثلاثة لا تمسّ السجل");
        strings.insert("URW Chancery L", "URW Chancery L");
        strings.insert("Ungroup", "فك المجموعة");
        strings.insert("Unlock Layer Group", "فتح قفل مجموعة الطبقات");
        strings.insert("Unlock Texture Set", "فتح قفل مجموعة الخامات");
        strings.insert("Unlock layer", "فتح قفل الطبقة");
        strings.insert("Untitled Brush", "فرشاة بلا اسم");
        strings.insert("Untitled Palette", "لوحة ألوان بلا اسم");
        strings.insert("Untitled Set", "مجموعة بلا اسم");
        strings.insert("Untitled library", "مكتبة بلا اسم");
        strings.insert("View", "العرض");
        strings.insert("Violet", "بنفسجي فاتح");
        strings.insert("While the pen hovers, drag a finger for opacity and pinch for size", "أثناء تحويم القلم، اسحب إصبعًا للعتامة وضمّ إصبعين للحجم");
        strings.insert("White", "أبيض");
        strings.insert("Yellow Green", "أصفر مخضر");
        strings.insert("Yellow Orange", "أصفر برتقالي");
        strings.insert("Your device ran low on memory. Closing other apps first may help.", "ذاكرة جهازك على وشك النفاد. قد يساعد إغلاق التطبيقات الأخرى أولًا.");
        strings.insert("Zoom in", "تكبير");
        strings.insert("Zoom in or out", "تكبير أو تصغير");
        strings.insert("Zoom out", "تصغير");
        strings.insert("it has no faces", "معدوم الأوجه");
        strings.insert("it has no texture coordinates", "معدوم إحصائيات الخامة");
        strings.insert("it is a point cloud, with no faces to paint", "إنها سحابة نقاط بلا أوجه للرسم عليها");
        strings.insert("□ + Pen", "□ + قلم");
        strings.insert("□ + Touch", "□ + لمس");
        strings
    })
}

/// `Grayish {name}`: a colour's name, the shade before it in English and after it in Arabic.
pub fn shade_grayish(name: &str) -> String {
    if arabic() { format!("{name} مائل للرمادي") } else { format!("Grayish {name}") }
}

/// `Dark {name}`: a colour's name, the shade before it in English and after it in Arabic.
pub fn shade_dark(name: &str) -> String {
    if arabic() { format!("{name} داكن") } else { format!("Dark {name}") }
}

/// `Light {name}`: a colour's name, the shade before it in English and after it in Arabic.
pub fn shade_light(name: &str) -> String {
    if arabic() { format!("{name} فاتح") } else { format!("Light {name}") }
}

/// `Free some space to keep saving. {loses}`: what saving would lose, after the sentence.
pub fn free_space(loses: impl std::fmt::Display) -> String {
    if arabic() {
        format!("فرّغ بعض المساحة لمتابعة الحفظ. {loses}")
    } else {
        format!("Free some space to keep saving. {loses}")
    }
}

/// `This {what} is too big for {label} on this device.`
pub fn too_big(what: impl std::fmt::Display, label: impl std::fmt::Display) -> String {
    if arabic() {
        format!("{what} هذا أكبر من أن يستوعبه {label} على هذا الجهاز.")
    } else {
        format!("This {what} is too big for {label} on this device.")
    }
}

/// `Delete {n} items?`: artworks and stacks together, counted as the artworks do.
pub fn delete_items(n: usize) -> String {
    if arabic() { format!("حذف {}؟", artworks_count(n)) } else { format!("Delete {n} items?") }
}

/// `Delete {n} stacks?`
pub fn delete_stacks(n: impl std::fmt::Display) -> String {
    if arabic() { format!("حذف {n} أكوام؟") } else { format!("Delete {n} stacks?") }
}

/// `Delete {n} artworks?`, the count in Arabic with the number's own form.
pub fn delete_artworks(n: usize) -> String {
    if arabic() {
        format!("حذف {}؟", artworks_count(n))
    } else if n == 1 {
        "Delete 1 artwork?".to_owned()
    } else {
        format!("Delete {n} artworks?")
    }
}

/// `Delete “{name}”?`
pub fn delete_named(name: impl std::fmt::Display) -> String {
    if arabic() { format!("حذف «{name}»؟") } else { format!("Delete \u{201c}{name}\u{201d}?") }
}

/// `3 artworks`, in Arabic with the number's own form: عمل واحد، عملان، 3 أعمال، 11 عملًا.
pub fn artworks_count(n: usize) -> String {
    if !arabic() {
        return if n == 1 { "1 artwork".to_owned() } else { format!("{n} artworks") };
    }
    match n {
        0 => "لا أعمال".to_owned(),
        1 => "عمل واحد".to_owned(),
        2 => "عملان".to_owned(),
        3..=10 => format!("{n} أعمال"),
        _ => format!("{n} عملًا"),
    }
}

/// `Its 2 artworks go with it.`: a stack's, deleted with it.
pub fn its_artworks_go(n: usize) -> String {
    if arabic() {
        "تُحذف معه أعماله كلها.".to_owned()
    } else {
        format!("Its {} {} with it.", artworks_count(n), if n == 1 { "goes" } else { "go" })
    }
}

/// `Their 3 artworks go with them.`: stacks', deleted with them.
pub fn their_artworks_go(n: usize) -> String {
    if arabic() {
        "تُحذف معها أعمالها كلها.".to_owned()
    } else {
        format!("Their {} {} with them.", artworks_count(n), if n == 1 { "goes" } else { "go" })
    }
}

/// `The stacks' artworks go with them, 4 artworks in all.`
pub fn stacks_artworks_go(n: usize) -> String {
    if arabic() {
        "تُحذف معها أعمال الأكوام كلها.".to_owned()
    } else {
        format!("The stacks' artworks go with them, {} in all.", artworks_count(n))
    }
}

/// `You can get it back from the trash.`: that what goes can come back (or them).
/// (his word for it: إرجاع, not استرجاع)
pub fn back_from_trash(one: bool) -> &'static str {
    match (arabic(), one) {
        (true, true) => "يمكن إرجاعه من «المحذوفات».",
        (true, false) => "يمكن إرجاعها من «المحذوفات».",
        (false, true) => "You can get it back from the trash.",
        (false, false) => "You can get them back from the trash.",
    }
}

/// Speaks Arabic ([`true`]) or English ([`false`]) from now on: what the apps' settings say.
#[uniffi::export]
pub fn set_interface_language(arabic: bool) {
    set_arabic(arabic);
}
