META = {
    "description": (
        "Graphics programming: GPU context setup, geometry, the graphics pipeline, render loop, shaders, textures, "
        "WebGL/OpenGL. MANDATORY: Execute FIRST for any rendering, shader, GPU, WebGL/OpenGL, texture, frame-loop or "
        "visual-artifact task. Do NOT skip — defaults (hints before init, wrong primitive topology, gamma-space "
        "lighting, z-fighting from a stretched far plane) produce blank screens and wrong colours. Trigger "
        "immediately for: OpenGL, WebGL, WebGL2, GLSL, shader, vertex, fragment, VAO, VBO, texture, UV, sampler, "
        "mipmap, depth buffer, z-fighting, render loop, swap buffers, requestAnimationFrame, canvas, GPU, clipping, "
        "primitive, triangle. DO NOT trigger for: CSS layout (ui), video codecs (media), browser caching (web)."
    )
}

OVERRIDES = {
    "Hardware Acceleration": {
        "law": "Rendering targets the GPU by default; a software path is the fallback, never the plan.",
        "why": "Real-time frame budgets assume hardware acceleration; choosing a software path silently spends the budget on the CPU.",
        "do": "Create the hardware-backed context first and treat software rendering as a declared fallback for unsupported devices.",
        "break": "A headless test renderer or a device with no GPU may deliberately use software rendering when output is checked offline; shipping the software path as the default is the defect.",
        "src": ["mdn-webgl-api", "learnopengl-hello-window"],
    },
    "Attribute Limits": {
        "law": "The number of vertex attributes a shader can declare is capped by the hardware.",
        "why": "Every attribute consumes a hardware slot; a layout that exceeds the guaranteed minimum works on one GPU and fails on another.",
        "do": "Pack data into vectors and stay within the guaranteed minimum of 16 four-component attributes.",
        "break": "A known target GPU may allow more attributes when the deployment hardware is fixed and checked; assuming more than the guaranteed minimum on unknown hardware is the defect.",
        "src": ["learnopengl-shaders"],
    },
    "Swap and Poll": {
        "law": "Each loop iteration draws a frame, swaps the buffers, and polls events.",
        "why": "A loop that draws without swapping shows nothing; one that never polls freezes the window; both are half a render loop.",
        "do": "Swap buffers and poll events every iteration, then check the stop condition.",
        "break": "An offscreen or headless render may skip swap and poll because no window exists; skipping them in a windowed app is the defect.",
        "src": ["learnopengl-hello-window"],
    },
    "Frame Budget": {
        "law": "A frame must finish inside its display budget (about 16.7 ms at 60 Hz) or the animation stutters.",
        "why": "The display asks for a frame on a fixed cadence; work beyond the budget pushes the loop into dropped frames and visible judder.",
        "do": "Measure frame time against the display cadence (16.7 ms at 60 Hz) and cut work that exceeds it.",
        "break": "A loading frame or a one-off capture may exceed the budget while the loop is paused anyway; an interactive loop that routinely overruns is the defect.",
        "src": ["mdn-requestanimationframe"],
    },
    "Vertex Transforms": {
        "law": "The vertex shader runs once per vertex and transforms its coordinates.",
        "why": "Per-vertex work belongs in the vertex stage; moving per-pixel colour into it produces flat, wrong-looking results.",
        "do": "Put coordinate transforms in the vertex shader and pass varyings to the fragment stage.",
        "break": "Deliberately flat or low-poly shading may compute colour per vertex to save fragment work when that look is intended; per-vertex lighting passed off as smooth shading is the defect.",
        "src": ["learnopengl-hello-triangle"],
    },
    "Sampling Told": {
        "law": "The shader must be told how to sample a texture; the sampler state is part of the contract.",
        "why": "Sampling behaviour — filtering, mipmaps, wrap — is configured explicitly; leaving it to chance gives different results per driver and scale.",
        "do": "Set and state filtering, mipmap and wrap modes for every texture sampler.",
        "break": "A pixel-art game may deliberately use nearest filtering to keep hard edges; defaulting to whatever the driver chooses is the defect.",
        "src": ["learnopengl-textures"],
    },
    "Wrapping Repeats": {
        "law": "Texture coordinates outside 0..1 wrap by repeating the texture unless another wrap mode is set.",
        "why": "The default wrap mode repeats the image, so an out-of-range UV tiles the texture instead of clamping it.",
        "do": "Choose the wrap mode explicitly: repeat for tiling, clamp for single images; author UVs inside 0..1 otherwise.",
        "break": "Tiling surfaces (floors, walls) deliberately use UVs beyond 1 to repeat; clamping everything is the defect there.",
        "src": ["learnopengl-textures"],
    },
    "Version 2 Broadens": {
        "law": "WebGL 2 supports much of the OpenGL ES 3.0 feature set that WebGL 1 lacks.",
        "why": "Features such as instancing and multiple render targets arrive with WebGL 2; writing only to the 1.0 feature set avoids them.",
        "do": "Target WebGL 2 where the audience's browsers support it and fall back to 1.0 only for the remainder.",
        "break": "A legacy or embedded browser audience may pin the code to WebGL 1 deliberately; using 2.0-only features without a fallback is the defect.",
        "src": ["mdn-webgl-api"],
    },
    "Hardware Decides": {
        "law": "The device's GPU and driver decide what WebGL can do; capabilities are queried, not assumed.",
        "why": "Limits, extensions and precision differ per device; assuming a capability that was not queried fails on the device that lacks it.",
        "do": "Query limits and extensions at startup and adapt the rendering path to what the device reports.",
        "break": "A known fleet may skip checks for capabilities every device in it is verified to have; assuming them for unknown devices is the defect.",
        "src": ["mdn-webgl-api"],
    },
    "Browser Support": {
        "law": "WebGL is supported in all modern browsers, but availability still depends on the device and its GPU.",
        "why": "Browser support is broad; a missing context on a specific device is still a reachable state that must be handled.",
        "do": "Create the context defensively and provide a message or fallback when it cannot be created.",
        "break": "An internal tool with a fixed browser and hardware baseline may omit the fallback; a public page that crashes without a context is the defect.",
        "src": ["mdn-webgl-api"],
    },
}

BREAKS = {
    "Initialize Before Configure": "A framework that initializes the library implicitly may let configuration come first; calling hints before explicit init in raw GLFW is the defect.",
    "Version Declared First": "A context may be created with defaults when only legacy fixed-function features are used; needing a core profile without declaring it first is the defect.",
    "Primitives Drawn": "A topology that deliberately assembles vertices into a strip for debugging or wireframe display is valid when that shape is intended; a wrong topology for the intended surface is the defect.",
    "Organization Specified": "Interleaved or separate buffers may be reorganised as long as buffer layout and shader declarations change together; changing one side alone is the defect.",
    "Clipping Discards": "Geometry that must cast shadows or feed a render-to-texture pass is not off-screen work to drop; assuming clipping removes it is the defect.",
    "Depth Precision": "A scene that genuinely spans near to far may need a logarithmic depth buffer or reversed-Z instead of moving the near plane; stretching the far plane and ignoring z-fighting is the defect.",
    "Managed Transformation": "A post-process or debug overlay that composites pixels in a full-screen pass is still pipeline work; hand-rasterising in application loops is the defect.",
    "Two Large Parts": "A bug caused by data or state (wrong buffer, unbound texture) may cross both parts; localising to geometry or raster first is still the fastest path.",
    "Keep Drawing Until Stopped": "A single-frame capture or screenshot tool legitimately draws once and stops; an interactive application that quits after one frame is the defect.",
    "Attributes Are the Input": "Computed or instanced attributes are still declared as inputs and fed from buffers or constants; assuming a shader global without declaration is the defect.",
    "Fragment Calculates Color": "Flat or per-vertex colour may be computed in the vertex shader deliberately for a stylised look; per-pixel effects placed in the vertex stage are the defect.",
    "Coordinates Zero to One": "Procedural or tiling UVs beyond 0..1 are legitimate when wrapping is intended; accidental out-of-range UVs are the defect.",
    "Linear Workflow": "A stylised pipeline may deliberately work in gamma space for a retro look when every stage agrees; mixing gamma and linear stages is the defect.",
    "Minimum Capability Mode": "A flagship experience may require extensions when a simpler fallback is offered beside it; offering only the minimum where the audience expects more is a product choice, not a default.",
}

GUIDES = [
    {
        "id": "context/initialize-context-before-configuring",
        "component": "Context",
        "title": "Initialize the windowing library, declare the context, then create the window",
        "description": "Call init first, set every context hint before window creation, and run one loop that draws, swaps and polls.",
        "when": [
            "setting up a new OpenGL or GLFW window and context",
            "the window opens with a legacy context or fails to create",
            "writing the main loop of a graphics application",
        ],
        "do": [
            "Initialize the windowing library before any hint or configuration call.",
            "Declare context version and profile hints before creating the window.",
            "Create the window and make its context current before loading GL functions.",
            "Run one loop that clears or draws, swaps buffers and polls events each iteration.",
            "Terminate the library only after the loop exits.",
        ],
        "code": [
            ("c",
             "#include <GLFW/glfw3.h>\n\n"
             "int main(void) {\n"
             "    if (!glfwInit()) return -1;                       /* 1. initialize first */\n"
             "    glfwWindowHint(GLFW_CONTEXT_VERSION_MAJOR, 3);   /* 2. declare the context before */\n"
             "    glfwWindowHint(GLFW_CONTEXT_VERSION_MINOR, 3);\n"
             "    glfwWindowHint(GLFW_OPENGL_PROFILE, GLFW_OPENGL_CORE_PROFILE);\n\n"
             "    GLFWwindow *window = glfwCreateWindow(800, 600, \"lucid\", NULL, NULL);\n"
             "    if (!window) { glfwTerminate(); return -1; }\n"
             "    glfwMakeContextCurrent(window);\n\n"
             "    while (!glfwWindowShouldClose(window)) {          /* 3. draw, swap, poll */\n"
             "        glClear(GL_COLOR_BUFFER_BIT);\n"
             "        glfwSwapBuffers(window);\n"
             "        glfwPollEvents();\n"
             "    }\n"
             "    glfwTerminate();\n"
             "    return 0;\n"
             "}"),
        ],
        "pitfalls": [
            "Hints or window creation before glfwInit → undefined behaviour from the first call.",
            "Setting the version hint after window creation → the context cannot be renegotiated.",
            "Drawing without swapping buffers → a blank window while the loop runs.",
            "Never polling events → the window freezes and the close button does nothing.",
        ],
        "verify": [
            "glfwInit returns true before any hint call (check the return value).",
            "The requested version and profile appear in the created context (glGetString(GL_VERSION)).",
            "The loop calls swap buffers and poll events on every iteration.",
            "Closing the window makes the loop condition false and glfwTerminate runs.",
        ],
        "sources": ["learnopengl-hello-window"],
    },
    {
        "id": "geometry/draw-triangles-from-a-vertex-buffer",
        "component": "Geometry",
        "title": "Match the primitive topology and attribute layout to the vertex buffer",
        "description": "Pack interleaved vertex data, describe each attribute's size and offset, and draw with the topology that assembles the intended shape.",
        "when": [
            "setting up a vertex buffer and attribute pointers",
            "a mesh renders as scattered points or the wrong shape",
            "adding a new attribute to an existing vertex layout",
        ],
        "do": [
            "Define the vertex struct and write its stride and attribute offsets down together.",
            "Pack the buffer in that layout and keep the shader declarations identical to it.",
            "Pick the primitive topology for the shape: triangles for surfaces, strips for lines.",
            "Stay within the guaranteed attribute count by packing data into vec4s.",
            "Draw with the vertex count derived from the buffer size and stride.",
        ],
        "code": [
            ("python",
             "import struct\n\n"
             "# Interleaved vertex: position (3 floats) + colour (3 floats) = 6 floats = 24 bytes\n"
             "VERTEX = struct.Struct(\"6f\")\n"
             "vertices = [\n"
             "    (0.0, 0.5, 0.0, 1.0, 0.0, 0.0),\n"
             "    (-0.5, -0.5, 0.0, 0.0, 1.0, 0.0),\n"
             "    (0.5, -0.5, 0.0, 0.0, 0.0, 1.0),\n"
             "]\n"
             "buffer = b\"\".join(VERTEX.pack(*v) for v in vertices)\n\n"
             "attributes = [(\"aPos\", 3, 0), (\"aColor\", 3, 3 * 4)]   # name, components, offset in bytes\n"
             "stride = VERTEX.size\n"
             "print(\"bytes:\", len(buffer), \"| stride:\", stride, \"| vertices:\", len(buffer) // stride)\n"
             "print(\"attributes:\", attributes, \"| topology: GL_TRIANGLES (3 vertices per triangle)\")"),
        ],
        "pitfalls": [
            "Offset in floats instead of bytes → attributes read from the middle of other fields.",
            "Stride missing the colour fields → every second vertex is garbage.",
            "Line-strip topology for a closed triangle → a missing closing edge.",
            "Buffer layout changed without updating shader declarations → silent wrong geometry.",
        ],
        "verify": [
            "The attribute offsets plus their sizes add up to the stride.",
            "Vertex count equals buffer byte length divided by stride.",
            "The topology matches the assembled shape in the rendered frame.",
            "The shader's input declarations match the attribute names and component counts.",
        ],
        "sources": ["learnopengl-hello-triangle", "learnopengl-shaders"],
    },
    {
        "id": "pipeline/localize-bug-to-pipeline-part",
        "component": "Pipeline",
        "title": "Localise a visual bug to a pipeline part and keep depth precision near the camera",
        "description": "Decide whether a symptom belongs to geometry or rasterisation, and move the near plane out before stretching the far plane.",
        "when": [
            "a scene shows z-fighting or flickering surfaces",
            "a visual bug could be geometry, shader or rasterisation",
            "choosing near and far clip planes for a perspective projection",
        ],
        "do": [
            "Decide whether the symptom is in 3D-to-2D geometry or in pixel colouring before editing code.",
            "Check clipping: geometry outside the view is discarded, not shaded.",
            "Compute how much depth-buffer range the first slice of the near-far span consumes.",
            "Push the near plane as far out as the scene allows; avoid stretching the far plane for unused range.",
            "Use reversed-Z or a logarithmic depth buffer when the scene genuinely spans near to far.",
        ],
        "code": [
            ("python",
             "def depth_at_fraction(near: float, far: float, fraction: float = 0.1) -> tuple[float, float]:\n"
             "    \"\"\"Depth-buffer value (0..1) at a point `fraction` of the way from near to far.\"\"\"\n"
             "    z = near + fraction * (far - near)\n"
             "    ndc = (far + near) / (far - near) - (2 * far * near) / ((far - near) * z)\n"
             "    return round(z, 2), round((ndc + 1) / 2, 4)\n\n"
             "for near, far in [(0.1, 100.0), (0.1, 1000.0), (1.0, 100.0)]:\n"
             "    z, depth = depth_at_fraction(near, far)\n"
             "    print(f\"near={near:<4} far={far:<6} -> z={z:<6} uses {depth} of the depth range\")"),
        ],
        "pitfalls": [
            "Stretching the far plane to 10,000 → most depth precision is spent in the first few metres and z-fighting starts.",
            "Near plane at 0.01 'just in case' → depth precision collapses near the camera.",
            "Changing shaders for a geometry-assembly bug → editing the wrong pipeline part.",
            "Ignoring clipping when profiling → off-screen geometry still costs vertex work.",
        ],
        "verify": [
            "The bug is attributed to a pipeline part before the fix is written.",
            "Depth-buffer usage for the near-far ratio is computed; moving the near plane out raises it.",
            "z-fighting disappears without raising the far plane beyond scene needs.",
            "Geometry known to be off-screen is confirmed discarded in a frame capture.",
        ],
        "sources": ["learnopengl-depth-testing", "learnopengl-hello-triangle"],
    },
    {
        "id": "render-loop/swap-poll-and-frame-budget",
        "component": "Render Loop",
        "title": "Swap and poll every frame, and keep each frame inside the display budget",
        "description": "Run one continuous loop driven by the display cadence, measuring frame time against 16.7 ms at 60 Hz.",
        "when": [
            "writing or reviewing an animation loop",
            "an animation stutters or drops frames",
            "deciding whether a frame's work fits the display budget",
        ],
        "do": [
            "Run one loop that draws and handles input until an explicit stop condition.",
            "Swap buffers and poll events every iteration of a windowed loop.",
            "Drive browser animation from requestAnimationFrame so frames align with repaints.",
            "Measure frame time against the cadence (16.7 ms at 60 Hz) and log overruns.",
            "Cut or defer work that exceeds the budget instead of letting the loop fall behind.",
        ],
        "code": [
            ("javascript",
             "let last = performance.now();\n"
             "let worst = 0;\n\n"
             "function frame(now) {\n"
             "  const dt = now - last;\n"
             "  last = now;\n"
             "  worst = Math.max(worst, dt);\n"
             "  if (dt > 16.7) console.warn(`over budget: ${dt.toFixed(1)} ms`);\n"
             "  render(dt);                      // draw this frame\n"
             "  requestAnimationFrame(frame);    // ask for the next frame before the next repaint\n"
             "}\n"
             "requestAnimationFrame(frame);"),
        ],
        "pitfalls": [
            "Drawing without swapping → the window stays blank.",
            "A setTimeout or setInterval loop for animation → frames drift against the display refresh.",
            "Heavy work inside the frame callback → overruns appear as stutter and dropped frames.",
            "Quitting after a single draw → that is a screenshot, not an application.",
        ],
        "verify": [
            "Every loop iteration draws, swaps and polls (or calls requestAnimationFrame).",
            "Frame times are logged and stay under 16.7 ms at 60 Hz for the interactive loop.",
            "Over-budget frames are identified with the work that caused them.",
            "The loop ends only on an explicit stop condition (window close, unmount, cancel).",
        ],
        "sources": ["learnopengl-hello-window", "mdn-requestanimationframe"],
    },
    {
        "id": "shaders/vertex-transforms-fragment-colours",
        "component": "Shaders",
        "title": "Transform coordinates in the vertex shader and decide colour in the fragment shader",
        "description": "Declare attributes as the vertex shader's inputs, pass varyings forward, and keep per-pixel effects in the fragment stage.",
        "when": [
            "writing or debugging a GLSL shader pair",
            "lighting or colour looks flat or wrong on a mesh",
            "an attribute does not reach the shader as expected",
        ],
        "do": [
            "Declare each vertex shader input as a named attribute matching the buffer layout.",
            "Transform coordinates in the vertex shader and pass results as out varyings.",
            "Receive the varyings in the fragment shader and compute the final per-pixel colour there.",
            "Keep lighting, shading and texture effects in the fragment stage.",
            "Stay within the hardware's attribute limit by packing data into vec4 inputs.",
        ],
        "code": [
            ("glsl",
             "// vertex shader: runs once per vertex\n"
             "#version 330 core\n"
             "layout (location = 0) in vec3 aPos;\n"
             "uniform mat4 model, view, projection;\n"
             "out vec3 vColor;\n"
             "void main() {\n"
             "    gl_Position = projection * view * model * vec4(aPos, 1.0);\n"
             "    vColor = aPos * 0.5 + 0.5;      // pass data to the fragment stage\n"
             "}\n\n"
             "// fragment shader: runs once per fragment (pixel candidate)\n"
             "#version 330 core\n"
             "in vec3 vColor;\n"
             "out vec4 FragColor;\n"
             "void main() {\n"
             "    FragColor = vec4(vColor, 1.0);  // per-pixel colour is decided here\n"
             "}"),
        ],
        "pitfalls": [
            "Lighting computed per vertex passed off as smooth → faceted highlights on low-poly meshes.",
            "Attribute name or location mismatch → the input silently reads zero.",
            "More attributes than the hardware allows → shader link failure on some GPUs.",
            "Declaring a uniform that is never set → black output with no error.",
        ],
        "verify": [
            "Each in attribute has a matching location and buffer layout entry.",
            "The vertex shader sets gl_Position; the fragment shader sets its out colour.",
            "Per-pixel effects live only in the fragment shader.",
            "The shader links without attribute-limit warnings on the target hardware.",
        ],
        "sources": ["learnopengl-shaders", "learnopengl-hello-triangle"],
    },
    {
        "id": "textures/sample-texture-with-explicit-state",
        "component": "Textures",
        "title": "Author UVs in 0..1 and state the wrap, filter and colour space explicitly",
        "description": "Set wrap and filter modes per texture, keep UVs inside 0..1 unless tiling is intended, and do lighting in linear space.",
        "when": [
            "a texture tiles unexpectedly or stretches at the edges",
            "textures look washed out or too dark after lighting",
            "configuring sampler parameters for a new material",
        ],
        "do": [
            "Author UV coordinates from (0,0) to (1,1) unless tiling is intended.",
            "Choose the wrap mode explicitly: repeat for tiling, clamp to edge for single images.",
            "State filtering and mipmap modes for every sampler instead of relying on driver defaults.",
            "Decode colour textures to linear on sample, light in linear space, encode once at output.",
            "State the sampling contract in the material definition next to the texture path.",
        ],
        "code": [
            ("python",
             "def wrap(uv: float, mode: str) -> float:\n"
             "    if mode == \"repeat\":\n"
             "        return uv - int(uv) if uv >= 0 else uv - int(uv) + 1.0\n"
             "    if mode == \"clamp\":\n"
             "        return min(1.0, max(0.0, uv))\n"
             "    raise ValueError(mode)\n\n"
             "for mode in (\"repeat\", \"clamp\"):\n"
             "    print(mode, [round(wrap(u, mode), 2) for u in (-0.25, 0.0, 0.5, 1.0, 1.25, 2.5)])\n"
             "# repeat: [-0.25, 0.0, 0.5, 0.0, 0.25, 0.5]  -> tiles the image\n"
             "# clamp:  [0.0, 0.0, 0.5, 1.0, 1.0, 1.0]    -> stretches the edge texel"),
        ],
        "pitfalls": [
            "UVs slightly above 1 with default repeat → a thin strip of the opposite edge appears.",
            "Lighting gamma-encoded textures directly → dark, muddy shading; blend and light in linear.",
            "Relying on default filtering → different results across drivers and at different scales.",
            "No mipmaps on minified textures → shimmering and aliasing in motion.",
        ],
        "verify": [
            "Out-of-range UVs only appear where tiling is intended.",
            "Wrap mode is set explicitly for every sampler (repeat or clamp).",
            "Colour textures are decoded to linear and the final output encoded once.",
            "Minified textures show no shimmer in motion (mipmaps enabled).",
        ],
        "sources": ["learnopengl-textures", "wikipedia-gamma-correction"],
    },
    {
        "id": "webgl/query-capabilities-and-fall-back",
        "component": "WebGL",
        "title": "Query device capabilities at startup and keep a fallback when no context exists",
        "description": "Create the context defensively, query limits and extensions instead of assuming them, and choose WebGL 2 with a WebGL 1 fallback.",
        "when": [
            "starting a WebGL renderer for a public web page",
            "a feature works on one device and fails on another",
            "deciding between WebGL 2 features and broader reach",
        ],
        "do": [
            "Try WebGL 2 first and fall back to WebGL 1 only for browsers without it.",
            "Handle a missing context with a visible fallback instead of throwing.",
            "Query limits (MAX_VERTEX_ATTRIBS and friends) and extensions at startup; never assume them.",
            "Keep a minimum-capability path for the broadest reach where features are optional.",
            "Log the reported version, limits and enabled extensions with the session.",
        ],
        "code": [
            ("javascript",
             "function createContext(canvas) {\n"
             "  const gl = canvas.getContext(\"webgl2\") || canvas.getContext(\"webgl\");\n"
             "  if (!gl) {\n"
             "    document.getElementById(\"fallback\").hidden = false;\n"
             "    return null;\n"
             "  }\n"
             "  const limits = {\n"
             "    version: typeof WebGL2RenderingContext !== \"undefined\" && gl instanceof WebGL2RenderingContext ? 2 : 1,\n"
             "    maxAttribs: gl.getParameter(gl.MAX_VERTEX_ATTRIBS),\n"
             "    maxTexture: gl.getParameter(gl.MAX_TEXTURE_SIZE),\n"
             "    floatTextures: !!gl.getExtension(\"OES_texture_float\"),\n"
             "  };\n"
             "  console.log(\"WebGL\", limits);\n"
             "  return { gl, limits };\n"
             "}"),
        ],
        "pitfalls": [
            "Assuming WebGL 2 everywhere → older or locked-down browsers get a blank canvas.",
            "Assuming an extension exists → the call silently returns null or throws.",
            "No fallback when getContext returns null → a broken page with no explanation.",
            "Hard-coding limits from the dev machine → layouts fail on smaller GPUs.",
        ],
        "verify": [
            "getContext returning null produces a visible fallback, not an exception.",
            "Limits and extensions are read with getParameter/getExtension before use.",
            "The WebGL version actually in use is logged at startup.",
            "The page renders on a device without WebGL 2 (or shows the fallback).",
        ],
        "sources": ["mdn-webgl-api"],
    },
]

OVERRIDES["Depth Precision"] = {
    "why": "Depth values concentrate near the near plane; stretching the far plane spends precision on z-fighting — the near-to-far ratio buys the artifact.",
    "do": "Push the near plane as far out as the scene allows; do not stretch the far plane for unused range.",
    "break": "A scene that genuinely spans near to far may need logarithmic depth or reversed-Z instead of moving the near plane; stretching the far plane and ignoring z-fighting is the defect.",
}
OVERRIDES["Linear Workflow"] = {
    "why": "Gamma encoding is a nonlinear display encoding; lighting or blending in encoded values compounds the curve and darkens wrongly.",
    "do": "Decode textures to linear on sample, light entirely in linear, and gamma-encode once at output.",
}
OVERRIDES["Frame Budget"] = {
    "law": "A frame must finish inside its display budget (about 16.7 ms at 60 Hz) or the animation stutters.",
    "why": "The display asks for a frame on a fixed cadence; work beyond the budget pushes the loop into dropped frames and visible judder.",
    "do": "Measure frame time against the display cadence (16.7 ms at 60 Hz) and cut work that exceeds it.",
    "break": "A loading frame or one-off capture may exceed the budget while the loop is paused; an interactive loop that routinely overruns is the defect.",
    "src": ["mdn-requestanimationframe"],
}
