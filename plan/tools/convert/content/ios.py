META = {
    "description": (
        "Native iOS development in Swift and SwiftUI: the Swift language, declarative views, @State and @Observable "
        "state, navigation, lists and their performance, SwiftData persistence, and Swift API design. MANDATORY: "
        "Execute FIRST for any Swift/SwiftUI view, state, navigation, list performance, persistence or API design "
        "task. Do NOT skip — defaults (imperative view mutation, synced state copies, unprofiled list fixes) produce "
        "stale views and dropped frames. Trigger immediately for: iOS, Swift, SwiftUI, @State, @Observable, "
        "NavigationStack, NavigationLink, SwiftData, @Model, ModelContainer, List performance, Dynamic Type, "
        "Instruments, Time Profiler, API naming. DO NOT trigger for: Android (android), cross-platform frameworks, "
        "or visual design choices (ui, ux)."
    )
}

OVERRIDES = {
    "Permanent Storage Shape": {
        "law": "Persisted data is modelled as objects whose properties are read from and written to permanent storage.",
        "why": "An object graph models the app's objects as used instead of flattening them into key-value storage by hand.",
        "do": "Model persisted data as SwiftData objects; read and write them through the framework.",
        "break": "A lone setting stays in UserDefaults; flattening linked objects into key-value storage is the defect.",
        "src": ["hws-swiftdata-intro", "apple-swiftdata-modelcontainer"],
    },
    "Observable Classes": {
        "law": "A class used with @State must be marked @Observable for views to update.",
        "why": "Classes lack structs' automatic observation; without @Observable the view shows stale values while the class changes.",
        "do": "Mark shared state classes @Observable, or keep their state in structs.",
        "break": "A service with no view-observed state needs no @Observable; a state-holding class left unobserved is the defect.",
        "src": ["hws-state-observable"],
    },
    "Single Source": {
        "law": "A value has one source of truth: the owner that declares it, never copies synced by hand.",
        "why": "Copies become several facts after the first change that misses one; the owner stays authoritative and copies go stale.",
        "do": "Declare the value once in its owner's @State or shared @Observable model and pass it down.",
        "break": "An isolated draft form may snapshot while editing; keeping two live copies in sync by hand is the defect.",
        "src": ["apple-swiftui-state", "hws-state-observable"],
    },
    "Language vs Toolkit": {
        "why": "The language builds programs but handles no user interfaces; confusing layers puts interface code in logic and logic in views.",
    },
    "One Language Many Platforms": {
        "why": "One Swift codebase targets iOS, macOS and other Apple platforms; splitting the language per platform splits shared logic.",
        "do": "Share Swift logic across platforms; keep toolkit code per platform.",
    },
    "Containers Compose": {
        "why": "A destination declared at the tap point keeps the graph visible; wiring transitions elsewhere hides it in callbacks.",
    },
    "Dynamic Type": {
        "why": "A layout designed only at the default size serves some users; fixed-height text containers clip readers who need larger text most.",
        "do": "Use semantic text styles, avoid fixed text heights, and test at accessibility sizes.",
        "break": "A fixed-size icon may stay fixed; fixed-height text containers clipping accessibility sizes are the defect.",
    },
    "Interactivity Signalled": {
        "why": "Users read the blue signal as tappable; fighting the default styling makes interactive elements look dead and dead ones look alive.",
        "do": "Let the framework signal interactivity; restyle only where the signal would mislead.",
    },
}

BREAKS = {
    "Clarity at Use": "A private helper read only by its author may take a shorter name; the clarity budget belongs to the public surface.",
    "Declared Once": "A throwaway prototype may favour brevity; shared library code used repeatedly may not.",
    "Fluent Calls": "A low-level C or Metal wrapper may keep the imported vocabulary; leaking foreign terms through a Swift-native API is the defect.",
    "Profile First": "A known hot path may skip a first profile when a trace already records it; guessing without profiling is the defect.",
    "Measure While Running": "A complexity review may precede a run, as long as the list claim is confirmed under the profiler; treating a guess as measured is the defect.",
    "Fix Where Measured": "A correctness bug in list identity may be fixed from the diff; calling a performance change confirmed without re-profiling is the defect.",
    "Container Owns the Stack": "A deep link may drive the container's programmatic path; keeping a separate hand-built stack beside it is the defect.",
    "Destination at the Link": "A deep link or state-restoration destination is declared on the programmatic path beside links; hiding destinations in callbacks is the defect.",
    "Title States Place": "A full-screen immersive canvas may omit a title; a pushed detail screen with no title leaves the user without a place.",
    "Model Defines Data": "A legacy migrated schema may keep an explicit mapping layer; hand-written save calls on a new model are the defect.",
    "Beyond Key-Value": "Lone settings and flags stay in UserDefaults; reaching for SwiftData for one preference adds a schema for a key-value fact.",
    "Permanent Storage Shape": "A lone setting needs no relations or queries and may stay in UserDefaults; flattening linked objects by hand is the defect.",
    "One Shared Copy": "A preview may own a throwaway local model; views of the live feature holding synced copies of shared state are the defect.",
    "Struct State Updates Views": "A shared value may live in an @Observable model instead of a view's @State; imperatively poking views is the defect.",
    "Observable Classes": "A service or formatter with no view-observed state needs no @Observable; a state-holding class left unobserved is the defect.",
    "Single Source": "An isolated draft form may hold a local snapshot while editing; keeping two live copies in sync by hand is the defect.",
    "Language vs Toolkit": "A tiny prototype may import SwiftUI in a logic file; letting interface frameworks dictate the model layer in shipping code is the defect.",
    "One Language Many Platforms": "A platform-specific gesture may stay in the platform toolkit; duplicating shared logic per platform instead of sharing plain Swift is the defect.",
    "Variables or Constants": "A value reassigned during init or iteration is var deliberately; declaring everything var by default is the defect.",
    "Body Describes State": "A heavy computation may be cached in the model the body reads; performing it inline in body or mutating views by hand is the defect.",
    "Containers Compose": "A custom container may compose views without NavigationStack when no navigation exists; wiring transitions in callbacks is the defect.",
    "Dynamic Type": "A fixed-size icon or canvas may stay fixed when it is not text; fixed-height text containers clipping accessibility sizes are the defect.",
    "Interactivity Signalled": "A custom button may restyle interaction when affordance stays obvious; stripping the signal from tappable text is the defect.",
}

GUIDES = [
    {
        "id": "api-design/name-for-the-call-site",
        "component": "API Design",
        "title": "Design Swift APIs by reading their call sites",
        "description": "Name methods and properties for clear, fluent uses, testing every design by reading real call sites in the caller's vocabulary.",
        "when": [
            "designing or reviewing a public Swift API",
            "a method or property name reads clearly at declaration but awkwardly at use",
            "choosing defaults or argument labels for a Swift type",
        ],
        "do": [
            "Write two or three realistic call sites before fixing the declaration.",
            "Name API elements in the caller's vocabulary so the use reads as a sentence.",
            "Keep each declaration once, and shape names and defaults around repeated uses.",
            "Read the call sites aloud and rename anything that needs translation.",
            "Spend naming polish on the public surface; keep private helpers brief.",
        ],
        "code": [
            ("swift",
             "// Read the call site first: the declaration serves these sentences.\n"
             "struct User {\n"
             "    var name: String\n"
             "}\n\n"
             "extension User {\n"
             "    // Fluent at use: user.renamed(to: \"Ada\")\n"
             "    func renamed(to newName: String) -> User {\n"
             "        var copy = self\n"
             "        copy.name = newName\n"
             "        return copy\n"
             "    }\n"
             "}\n\n"
             "let user = User(name: \"Grace\")\n"
             "let updated = user.renamed(to: \"Ada\")\n"
             "print(updated.name)  // Ada"),
        ],
        "pitfalls": [
            "Naming from the implementation's vocabulary → every caller translates.",
            "Choosing argument labels before writing call sites → awkward uses go unnoticed.",
            "Abbreviating public names to save typing → repeated uses pay the riddle each time.",
            "Restating parameter types in names → noise that goes stale when the type changes.",
        ],
        "verify": [
            "At least two realistic call sites were written and read before finalising the name.",
            "Each call site reads fluently in the caller's vocabulary.",
            "Public names are clear at the point of use; private helpers stay brief.",
            "No name repeats a type already stated by its declaration.",
        ],
        "sources": ["swift-api-guidelines", "hws-swift-overview"],
    },
    {
        "id": "lists/profile-before-optimising",
        "component": "Lists",
        "title": "Profile a slow SwiftUI List, fix the measured hotspot, then profile again",
        "description": "Reproduce the slow list under Time Profiler, change only the measured hotspot, and re-profile to confirm the cost moved.",
        "when": [
            "a SwiftUI List drops frames while scrolling or updating",
            "someone proposes a list optimisation based on reading the code",
            "a list fix needs confirmation that it helped",
        ],
        "do": [
            "Reproduce the slow interaction in the simulator or on device.",
            "Record a Time Profiler trace of the exact scrolling or update interaction.",
            "Identify the hottest work in the trace and keep each row's identity stable.",
            "Change the measured hotspot first; measure any second fix separately.",
            "Re-take the profile after the change and compare frame cost.",
        ],
        "code": [
            ("bash",
             "# Record the slow interaction with Time Profiler, then inspect the hottest stack.\n"
             "xcrun xctrace record --template 'Time Profiler' \\\n"
             "  --device booted --output list-scroll.trace --launch -- com.example.app\n"
             "# After the run, open list-scroll.trace in Instruments and read the heaviest frames.\n"
             "open list-scroll.trace"),
        ],
        "pitfalls": [
            "Optimising by guesswork → effort lands on code that was never slow.",
            "Changing several things at once → nobody knows which change moved the cost.",
            "Measuring on a tiny dataset → the cost only appears under real data.",
            "Skipping the second profile → regressions hide behind an unverified fix.",
        ],
        "verify": [
            "A Time Profiler trace of the slow interaction exists.",
            "The fix names the hotspot the trace reported, not a guessed one.",
            "A second profile after the fix shows the cost moved or the frame restored.",
            "Row identity is stable so SwiftUI can diff updates instead of rebuilding rows.",
        ],
        "sources": ["hws-list-updates", "apple-swiftui-list"],
    },
    {
        "id": "navigation/declare-destinations-at-the-link",
        "component": "Navigation",
        "title": "Let NavigationStack own the path and declare each destination at its link",
        "description": "Build navigation with NavigationStack, value-based NavigationLink, navigationDestination and a title on every pushed screen.",
        "when": [
            "adding a push navigation flow in SwiftUI",
            "hand-managed navigation state is fighting the back button",
            "a deep link must open a destination inside the existing stack",
        ],
        "do": [
            "Wrap the flow in a NavigationStack and let it own the path.",
            "Give destinations a value type and declare navigationDestination for that type.",
            "Place NavigationLink(value:) where the user taps it.",
            "Set navigationTitle on every pushed destination in the content's own terms.",
            "For deep links, drive the container's path with the same destination types.",
        ],
        "code": [
            ("swift",
             "struct Item: Hashable, Identifiable {\n"
             "    let id: UUID\n"
             "    let title: String\n"
             "}\n\n"
             "struct ItemListView: View {\n"
             "    let items: [Item]\n\n"
             "    var body: some View {\n"
             "        NavigationStack {\n"
             "            List(items) { item in\n"
             "                NavigationLink(value: item) { Text(item.title) }\n"
             "            }\n"
             "            .navigationTitle(\"Items\")\n"
             "            .navigationDestination(for: Item.self) { item in\n"
             "                ItemDetailView(item: item)\n"
             "                    .navigationTitle(item.title)\n"
             "            }\n"
             "        }\n"
             "    }\n"
             "}"),
        ],
        "pitfalls": [
            "Hand-managed navigation stacks → back behaviour and state restoration break.",
            "Destinations wired in distant callbacks → the navigation graph is hidden.",
            "A pushed view with no navigationTitle → the user cannot tell where they are.",
            "A separate deep-link path beside the links → two navigation graphs drift.",
        ],
        "verify": [
            "The flow uses NavigationStack; no hand-built stack duplicates its job.",
            "Every destination is declared at its link or on the stack's programmatic path.",
            "Every pushed screen sets a navigationTitle.",
            "Deep links reuse the same destination types as the links.",
        ],
        "sources": ["hws-navigationview", "hws-state-observable"],
    },
    {
        "id": "persistence/model-data-with-swiftdata",
        "component": "Persistence",
        "title": "Model persisted objects with SwiftData @Model and a ModelContainer",
        "description": "Declare each persisted type as an @Model class, install a ModelContainer, query with @Query, and keep UserDefaults for lone settings.",
        "when": [
            "adding persistence to a SwiftUI app",
            "data needs sorting, querying or linking between objects",
            "deciding between SwiftData, Codable and UserDefaults",
        ],
        "do": [
            "Declare each persisted type once as an @Model class with the properties it stores.",
            "Attach a ModelContainer to the app's scene.",
            "Read and write objects through the model context and @Query rather than hand-written files.",
            "Use SwiftData when data sorts, queries or links; keep lone settings in UserDefaults.",
            "Let the framework save changes; call save explicitly only at meaningful boundaries.",
        ],
        "code": [
            ("swift",
             "import SwiftData\n"
             "import SwiftUI\n\n"
             "@Model\n"
             "final class TaskItem {\n"
             "    var title: String\n"
             "    var isDone: Bool\n\n"
             "    init(title: String, isDone: Bool = false) {\n"
             "        self.title = title\n"
             "        self.isDone = isDone\n"
             "    }\n"
             "}\n\n"
             "@main\n"
             "struct TasksApp: App {\n"
             "    var body: some Scene {\n"
             "        WindowGroup { ContentView() }\n"
             "            .modelContainer(for: TaskItem.self)\n"
             "    }\n"
             "}"),
        ],
        "pitfalls": [
            "Hand-written serialisation beside @Model → two schemas to keep aligned.",
            "Reaching for SwiftData for a single toggle → schema and container for a key-value fact.",
            "Flattening linked objects into key-value storage → relations become manual lookups.",
            "Saving after every keystroke by hand → needless I/O the framework already manages.",
        ],
        "verify": [
            "Each persisted type is declared once as an @Model class.",
            "A ModelContainer is installed on the app scene and used by its views.",
            "Queries and sorting go through SwiftData; lone settings stay in UserDefaults.",
            "The schema matches the properties the app reads and writes.",
        ],
        "sources": ["hws-swiftdata-intro", "apple-swiftdata-modelcontainer"],
    },
    {
        "id": "state/one-observable-source-of-truth",
        "component": "State",
        "title": "Keep shared state in one @Observable model and one source of truth",
        "description": "Use @State for view-local value types, one @Observable class for shared state, and pass the model instead of syncing copies.",
        "when": [
            "two views need to show and update the same data",
            "a view shows stale values when data changes",
            "deciding between @State, @Observable and @Environment",
        ],
        "do": [
            "Keep view-local value state in @State structs so changes redraw the view.",
            "Put state shared by many views in one @Observable class.",
            "Create the shared model once with @State or at the app level, then inject it.",
            "Let views read and mutate the model; never keep hand-synced copies.",
            "Derive computed values instead of storing the same fact twice.",
        ],
        "code": [
            ("swift",
             "import Observation\n"
             "import SwiftUI\n\n"
             "@Observable\n"
             "final class CounterModel {\n"
             "    var count = 0\n\n"
             "    func increment() { count += 1 }\n"
             "}\n\n"
             "struct CounterView: View {\n"
             "    @State private var model = CounterModel()\n\n"
             "    var body: some View {\n"
             "        VStack {\n"
             "            Text(\"Count: \\(model.count)\")\n"
             "            Button(\"Add\") { model.increment() }\n"
             "        }\n"
             "    }\n"
             "}"),
        ],
        "pitfalls": [
            "Shared state copied into each view's @State → copies diverge on the first missed sync.",
            "A class used with @State but not @Observable → the view shows stale values.",
            "Recreating an @Observable model inside every body evaluation → state resets on redraw.",
            "Storing the same fact twice and syncing by hand → two truths after the first update.",
        ],
        "verify": [
            "View-local value state uses @State on a struct.",
            "Shared state lives in one @Observable class owned at a stable scope.",
            "No view holds a synced copy of shared state.",
            "Changing the model redraws every view that reads it.",
        ],
        "sources": ["hws-state-observable", "apple-swiftui-state"],
    },
    {
        "id": "swift/separate-language-from-toolkit",
        "component": "Swift",
        "title": "Keep logic in plain Swift and interface code in the toolkit",
        "description": "Share plain Swift models and logic across Apple platforms, default to let constants, and leave SwiftUI or UIKit to the view layer.",
        "when": [
            "deciding where logic belongs in a Swift app",
            "sharing code between iOS and macOS targets",
            "choosing between let and var or between Swift and SwiftUI types",
        ],
        "do": [
            "Write models, validation and business rules in plain Swift with no UI imports.",
            "Render that logic with SwiftUI on each platform rather than splitting the logic.",
            "Default to let constants and switch to var only where a value truly changes.",
            "Keep view code in views and logic out of view bodies.",
        ],
        "code": [
            ("swift",
             "// Plain Swift: shared across iOS, macOS and tests.\n"
             "struct PriceCalculator {\n"
             "    let rate: Double\n\n"
             "    func total(for quantity: Int) -> Double {\n"
             "        Double(quantity) * rate\n"
             "    }\n"
             "}\n\n"
             "// Constants by default; var only when the value must change.\n"
             "let calculator = PriceCalculator(rate: 4.5)\n"
             "var quantity = 2\n"
             "quantity += 1\n"
             "print(calculator.total(for: quantity))  // 13.5"),
        ],
        "pitfalls": [
            "Importing SwiftUI in a logic file → the model layer couples to one toolkit.",
            "Duplicating shared logic per platform → two behaviours drift apart.",
            "Declaring everything var by default → writes the design never intended.",
            "Pushing interface styling into plain Swift models → platform code becomes untestable.",
        ],
        "verify": [
            "Models and business rules compile without importing SwiftUI or UIKit.",
            "Platform-specific views render the shared plain-Swift logic.",
            "Values that never change are declared with let.",
            "View bodies contain display logic, not business rules.",
        ],
        "sources": ["hws-swift-overview", "hws-variables-constants"],
    },
    {
        "id": "swiftui-views/describe-state-and-scale-type",
        "component": "SwiftUI Views",
        "title": "Describe the interface from state and let Dynamic Type scale the text",
        "description": "Write bodies that read from state, compose views in containers, keep default interaction signals and semantic text styles that survive accessibility sizes.",
        "when": [
            "building or reviewing a SwiftUI view",
            "a view stops updating or updates imperatively",
            "text clips at large Dynamic Type sizes or taps do not look interactive",
        ],
        "do": [
            "Make the body a pure description of the current state; change state to change the view.",
            "Compose views inside containers and declare destinations at their links.",
            "Use semantic text styles and avoid fixed heights on text containers.",
            "Let SwiftUI signal interactivity by default; restyle only where it would mislead.",
            "Test layouts at the largest accessibility Dynamic Type sizes.",
        ],
        "code": [
            ("swift",
             "struct MessageRow: View {\n"
             "    let message: Message\n"
             "    @State private var isExpanded = false\n\n"
             "    var body: some View {\n"
             "        VStack(alignment: .leading, spacing: 8) {\n"
             "            Text(message.title)\n"
             "                .font(.headline)\n"
             "            if isExpanded {\n"
             "                Text(message.body)\n"
             "                    .font(.body)\n"
             "            }\n"
             "            Button(isExpanded ? \"Show less\" : \"Show more\") {\n"
             "                isExpanded.toggle()\n"
             "            }\n"
             "        }\n"
             "        .padding()\n"
             "    }\n"
             "}"),
        ],
        "pitfalls": [
            "Imperatively poking views to match data → views drift from state.",
            "Fixed heights or font sizes on text → clipping at accessibility sizes.",
            "Removing SwiftUI's interaction styling with no replacement → tappable text looks dead.",
            "Destinations wired in callbacks outside containers → the navigation graph disappears.",
        ],
        "verify": [
            "Every view body is a function of its state with no imperative view mutation.",
            "Text uses semantic styles and survives the largest Dynamic Type sizes.",
            "Tappable elements keep a visible interaction signal.",
            "Navigation destinations are declared at their links inside a container.",
        ],
        "sources": ["hws-state-observable", "hws-navigationview", "apple-hig-accessibility"],
    },
]
