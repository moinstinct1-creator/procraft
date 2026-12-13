package io.github.artcraftandroid.procraft.i18n

/**
 * The Arabic of the strings that carry a value in them, and of the pieces of a sentence the code
 * builds: Arabic puts the value somewhere else than English does, so each of these is the line of
 * the workbook he approved (its row named in the comment) rather than a lookup by the English.
 */
internal object ArPhrases {
    /** Transform the selection only: the arrow's option, the transform taking the selected region alone. */
    fun selectionOnly(): String =
        if (Lang.arabic) "تحويل التحديد فقط" else "Transform the selection only"

    /** Tap the part you want to transform on the canvas. */
    fun tapThePart(): String =
        if (Lang.arabic) "دوس على الجزء اللي عايز تحوّله في اللوحة." else "Tap the part you want to transform on the canvas."

    /** Select the part with the Selection tool first, then transform it on its own. */
    fun selectFirst(): String =
        if (Lang.arabic) "حدّد الجزء بأداة «تحديد» أولًا، ثم حوّله وحده." else "Select the part with the Selection tool first, then transform it on its own."

    /** “${it.name}” goes, and its settings with it. (row 128) */
    fun pluginRemoved(name: Any?): String =
        if (Lang.arabic) "سيُحذف \"$name\" مع إعداداته." else "“$name” goes, and its settings with it."

    /** Last reset point: $at (row 283) */
    fun lastResetPoint(at: Any?): String =
        if (Lang.arabic) "آخر نقطة تصفير: $at" else "Last reset point: $at"

    /** “${it.name}” is on every mesh of this texture set. (row 508) */
    fun sharedLayer(name: Any?): String =
        if (Lang.arabic) "\"$name\" موجود على كل شبكات مجموعة الخامات هذه." else "“$name” is on every mesh of this texture set."

    /** “${l.name}” can't be changed while it is locked. (row 509) */
    fun locked(name: Any?): String =
        if (Lang.arabic) "لا يمكن تغيير \"$name\" وهو مقفل." else "“$name” can't be changed while it is locked."

    /** “${l.name}” can't be liquified while its alpha is locked. (row 510) */
    fun alphaLocked(name: Any?): String =
        if (Lang.arabic) "لا يمكن تسييل \"$name\" وشفافيته مقفلة." else "“$name” can't be liquified while its alpha is locked."

    /** “${l.name}” holds no layers to change. (row 511) */
    fun noLayers(name: Any?): String =
        if (Lang.arabic) "\"$name\" لا يحتوي على طبقات لتغييرها." else "“$name” holds no layers to change."

    /** “${l.name}” is a group: choose one of the layers in it. (row 512) */
    fun group(name: Any?): String =
        if (Lang.arabic) "\"$name\" مجموعة: اختر إحدى طبقاتها." else "“$name” is a group: choose one of the layers in it."

    /** This file has more layers than a canvas its size can hold (${outcome.most}). (row 636) */
    fun tooManyPsdLayers(most: Any?): String =
        if (Lang.arabic) "يحتوي هذا الملف على طبقات أكثر مما تستوعبه لوحة بهذا الحجم ($most)." else "This file has more layers than a canvas its size can hold ($most)."

    /** This model can't be opened: $it. (row 653) */
    fun modelUnopened(why: Any?): String =
        if (Lang.arabic) "تعذّر فتح هذا المجسّم: $why." else "This model can't be opened: $why."

    /** This PDF has more pages than a canvas its size can hold as layers (${outcome.most}). (row 656) */
    fun tooManyPdfPages(most: Any?): String =
        if (Lang.arabic) "يحتوي ملف PDF هذا على صفحات أكثر مما تستوعبه لوحة بهذا الحجم كطبقات ($most)." else "This PDF has more pages than a canvas its size can hold as layers ($most)."

    /** Saved $saved of ${files.size} to Gallery (row 689) */
    fun savedToGallery(saved: Any?, of: Any?): String =
        if (Lang.arabic) "حُفظ $saved من $of في المعرض" else "Saved $saved of $of to Gallery"

    /** Delete “${a.name}”? (rows 699, 700) */
    fun delete(name: Any?): String =
        if (Lang.arabic) "حذف \"$name\"؟" else "Delete “$name”?"

    /** Its ${st.artworks.size} artworks go with it. You can get them back from the trash. (row 702) */
    fun itsArtworksGo(count: Any?): String =
        if (Lang.arabic) {
            "ستُحذف معها $count من الأعمال. ويمكن إرجاعها من «المحذوفات»."
        } else {
            "Its $count artworks go with it. You can get them back from the trash."
        }

    /** This is ProCraft's 32-bit version ... and your artworks stay. (row 117) */
    fun wrongBuild(): String =
        if (Lang.arabic) {
            "هذه نسخة ProCraft بدقة 32 بت، للأجهزة اللوحية الأقدم. هذا الجهاز يشغّل نسخة 64 بت، وهي التي تتوقعها " +
                "إصدارات Android الأحدث: ثبّت الملف المنتهي بـ arm64.apk فوق هذه النسخة، وستبقى أعمالك كما هي."
        } else {
            "This is ProCraft's 32-bit version, for older tablets. This tablet runs the 64-bit one, which newer " +
                "Android expects: install the file ending in arm64.apk over this one, and your artworks stay."
        }

    /** Painting on this model may not go as expected because of: (row 483), then what, a line each. */
    fun modelWarnings(what: String): String =
        if (Lang.arabic) "قد لا يُرسَم على هذا المجسّم كما هو متوقع بسبب:\n$what" else "Painting on this model may not go as expected because of:\n$what"

    /** “$name” can't be changed while (row 507), then what hides it. */
    fun changedWhile(name: Any?): String =
        if (Lang.arabic) "لا يمكن تغيير \"$name\" أثناء " else "“$name” can't be changed while "

    /** Snapped to (row 1054), then what the stroke snapped to. */
    fun snappedTo(): String = if (Lang.arabic) "انطبق على " else "Snapped to "

    /** (what the tool does) with the current brush (row 1074) */
    fun withCurrentBrush(): String = if (Lang.arabic) " بالفرشاة الحالية" else " with the current brush"

    /**
     * A done notice for a setting that was switched: "Advanced Mesh on". The workbook left the two
     * words to him; he chose تشغيل and إيقاف.
     */
    fun settingNotice(name: String, on: Boolean): String =
        if (Lang.arabic) "$name ${if (on) "تشغيل" else "إيقاف"}" else "$name ${if (on) "on" else "off"}"

    /**
     * The Arabic of names the core hands the screen in English: the blend modes the workbook has no
     * line for yet. Kept here so the generated tables stay as they are generated; a wording he
     * changes goes into the workbook and the line comes out of here.
     */
    private val names = mapOf(
        // the app's own name wherever it is drawn through t()
        "ProCraft" to "المرسم",
        // the trash (المحذوفات: his word for it), waiting for its rows in the workbook
        "Trash" to "المحذوفات",
        "Restore" to "إرجاع",
        "Delete Permanently" to "حذف نهائي",
        "Delete Permanently?" to "حذف نهائي؟",
        "There is no getting it back." to "لا رجعة بعده.",
        "Empty the Trash" to "تفريغ المحذوفات",
        "Empty the Trash?" to "تفريغ المحذوفات؟",
        "What is in the Trash goes for good." to "يُحذف ما في المحذوفات حذفًا نهائيًا، ولا رجعة بعده.",
        "Nothing in the Trash." to "لا شيء في المحذوفات.",
        "What you delete from the gallery waits here until you empty it." to
            "ما تحذفه من المعرض يبقى هنا حتى تُفرّغه.",
        "It was not put back. Try again." to "لم يُرجَع. أعد المحاولة.",
        "You can get it back from the trash." to "يمكن إرجاعه من «المحذوفات».",
        "Turning the canvas…" to "جارٍ تدوير اللوحة…",
        // the kufic plugin's own rows in the Canvas tab, waiting for their rows in the workbook
        "The lattice" to "الكوفي",
        "Drawing" to "رسم حر",
        "Cells across" to "خلايا بالعرض",
        "Cells down" to "خلايا بالطول",
        "Rotate a quarter turn" to "تدوير ربع لفة",
        "Multiply" to "ضرب",
        "Color Burn" to "حرق اللون",
        "Linear Burn" to "حرق خطي",
        "Darker Color" to "لون أغمق",
        "Color Dodge" to "تفتيح لوني",
        "Lighter Color" to "لون أفتح",
        "Overlay" to "تراكب",
        "Soft Light" to "ضوء ناعم",
        "Hard Light" to "ضوء قوي",
        "Vivid Light" to "ضوء ساطع",
        "Linear Light" to "ضوء خطي",
        "Pin Light" to "ضوء نقطي",
        "Hard Mix" to "مزج قوي",
        "Difference" to "فرق",
        "Exclusion" to "استبعاد",
        "Luminosity" to "الإضاءة",
    )

    /** The app's own name as the interface says it: «المرسم» in Arabic, and ProCraft in English. */
    fun appName(): String = if (Lang.arabic) "المرسم" else "ProCraft"

    /** About the app: «حول المرسم». */
    fun aboutApp(): String = if (Lang.arabic) "حول المرسم" else "About ProCraft"

    /** [english]'s Arabic from the names kept here, if one is. */
    fun handKept(english: String): String? = names[english]

    /** A layer's name as the panel shows it: the core's "Layer 3" is «طبقة 3», and his own names stay his. */
    fun layerName(name: String): String {
        if (!Lang.arabic) return name
        val counted = Regex("^(Layer|Group|Frame|Page|Texture Set) ([0-9]+)$").find(name)
        if (counted != null) {
            val word = when (counted.groupValues[1]) {
                "Layer" -> "طبقة"
                "Group" -> "مجموعة"
                "Frame" -> "إطار"
                "Page" -> "صفحة"
                else -> "مجموعة خامات"
            }
            return "$word ${counted.groupValues[2]}"
        }
        return t(name)
    }
}
