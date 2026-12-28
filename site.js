(() => {
  const SITE_I18N = {
    en: {
      pageTitle: "GeoLab · Free Public Beta · Real-Device iOS Location QA Without Xcode",
      navWorkbench: "Workbench",
      navDownload: "Download",
      navCiMcp: "CI & MCP",
      navGuides: "Guides",
      navPricing: "Public Beta",
      navLegal: "Legal & EULA",
      navCta: "Free Public Beta",
      heroTitle: "Real-device iOS location QA without Xcode",
      heroSubtitle: "Replay GPX telemetry, inject multipath GPS drift, and verify geofences across physical iPhones from a 2 MB Rust workbench. 100% free during Public Beta.",
      heroCta: "Download free Public Beta",
      corridorSf: "San Francisco urban canyon",
      corridorSh: "Shanghai cross-river datum audit",
      corridorTyo: "Tokyo retail geofence loop",
      driftLabel: "Multipath drift",
      riderUnitLabel: "Rider iPhone 16 Pro (WGS-84)",
      driverUnitLabel: "Driver iPhone 15 (WGS-84)",
      datumShiftLabel: "GCJ-02 / BD-09 datum shift",
      gfStateLabel: "Geofence assertion state",
      dlHeading: "Install in ten seconds on macOS, Windows, or Linux",
      dlIntro: "All Team and QA features (10-device synchronization, GPX drift, tunnel dropout, REST API, and MCP server) are unlocked out of the box with zero registration or license key required.",
      copyCmdBtn: "Copy command",
      copiedCmdBtn: "Copied!",
      capHeading: "Test the messy edge cases field drivers actually hit",
      capIntro: "Static map pins miss the bugs that break ride-hail dispatch, turn-by-turn navigation, and fitness tracking in production. GeoLab drives official Apple DVT location services with deterministic physics so every QA run is reproducible.",
      capItem1: "Deterministic Gaussian GPS drift: Stress-test Kalman filters and snap-to-road logic with seeded meter-accurate multipath noise.",
      capItem2: "Tunnel and garage signal dropouts: Freeze coordinate delivery mid-route to verify stale-fix recovery and dead-reckoning fallbacks.",
      capItem3: "Synchronized multi-device fleets: Move rider and courier iPhones simultaneously over USB or local Wi-Fi RPPairing from macOS, Windows, or Linux.",
      capItem4: "Sub-centimeter China datum auditing: Inspect WGS-84, GCJ-02, and BD-09 coordinates side by side with exact geodesic offset distance.",
      autoHeading: "Scriptable in CI pipelines and AI testing agents",
      autoIntro: "Run headless location regression suites next to XCTest, Appium, or Maestro, or expose real iOS hardware directly to MCP-compatible coding agents.",
      tabCli: "Headless CLI",
      tabRest: "REST Automation API",
      tabMcp: "AI Agent MCP Server",
      priceHeading: "Free full-feature access during Public Beta",
      priceIntro: "We are opening all Indie Pro and Team QA capabilities at $0 while collecting engineering feedback. Download today with zero account signup or credit card.",
      betaFreePeriod: "free in Public Beta",
      betaDownloadBtn: "Download free beta",
      starEarlyBirdBtn: "Star on GitHub & use free",
      customLabel: "Custom",
      t1Name: "Community",
      t1Period: "forever (MIT open core)",
      t1Desc: "Single-device CLI coordinate injection and datum conversion for individual debugging.",
      t1F1: "1 active USB iOS device",
      t1F2: "Static WGS-84, GCJ-02, and BD-09 fixes",
      t1F3: "Virtual QA sandbox preview",
      t1F4: "Open-source Rust CLI binary",
      t1Btn: "View source on GitHub",
      t2Name: "Indie Pro",
      t2Desc: "Full desktop Studio workbench for iOS engineers testing routes and sensor anomalies.",
      t2F1: "Up to 3 concurrent iOS devices (USB & Wi-Fi)",
      t2F2: "GPX, KML, GeoJSON, and CSV route replay",
      t2F3: "Gaussian GPS drift & tunnel dropout simulation",
      t2F4: "macOS, Windows, and Linux Studio app",
      t3Name: "Team & QA",
      t3Desc: "Built for mobile QA teams running multi-device dispatch tests and CI automation.",
      t3F1: "Up to 10 concurrent devices per runner",
      t3F2: "Headless REST API & MCP Server for AI agents",
      t3F3: "Circular geofence Enter/Exit JSON reports",
      t3F4: "Priority iOS beta protocol updates",
      t4Name: "Enterprise & SDK",
      t4Period: "embeddable SDK",
      t4Desc: "Embeddable Rust and C ABI core library for device farms and automotive QA labs.",
      t4F1: "Unlimited hardware device pools",
      t4F2: "Embeddable static library & C header",
      t4F3: "Air-gapped site deployment",
      t4F4: "Custom protocol integration support",
      t4Btn: "Request SDK / feedback",
      guidesHeading: "iOS location engineering & QA technical guides",
      guidesIntro: "Deep dives into Apple DVT protocols, multi-datum geodesy, and CI test automation.",
      g1Title: "Simulate iOS 18+ GPX Routes on Windows, Linux & macOS Without Xcode",
      g1Desc: "How CoreDevice, RPPairing, and RSD tunnels enable real-device route replay from a 2 MB binary.",
      g2Title: "Fixing the 500m China Map Offset on iOS: WGS-84 vs GCJ-02 vs BD-09",
      g2Desc: "Why map coordinates land blocks away on iOS hardware and how 30-round fixed-point inversion solves it.",
      g3Title: "Automate Real-Device iOS Location QA with AI Agents & MCP",
      g3Desc: "Wiring physical iPhones into Cursor, Claude Code, and headless GitHub Actions runners.",
      compHeading: "Built strictly for authorized software engineering and QA",
      compP1: "GeoLab communicates exclusively with Apple's official Developer Mode DVT LocationSimulation service on devices you own and pair explicitly. It never modifies third-party application binaries, never hooks system processes, and does not redistribute proprietary Apple disk images.",
      compP2: "Use of GeoLab to falsify workplace attendance, manipulate commercial dispatch platforms, or violate third-party terms of service is strictly prohibited under our End-User License Agreement.",
      footerNote: "Precision iOS LBS testing and telemetry simulation powered by Rust. Open Public Beta.",
      footReleases: "Releases",
      footTerms: "Terms & EULA",
      footRefunds: "Refund Policy",
      footPrivacy: "Privacy Policy",
      footContact: "Contact",
      riderCanvasTag: "iPhone 16 Pro · Rider",
      driverCanvasTag: "iPhone 15 · Driver",
      enterAsserted: (who) => `ENTER asserted (${who} inside zone)`,
      monitoringZone: (z) => `Monitoring ${z}`,
    },
    zh: {
      pageTitle: "GeoLab · 公测全功能免费开放 · 无需 Xcode 的 iOS 真机位置测试台",
      navWorkbench: "在线体验",
      navDownload: "免费下载",
      navCiMcp: "CI 与 MCP",
      navGuides: "技术指南",
      navPricing: "公测权益",
      navLegal: "法律与 EULA",
      navCta: "免费下载公测版",
      heroTitle: "无需安装 Xcode 的 iOS 真机位置测试台",
      heroSubtitle: "仅 2 MB 纯 Rust 原生引擎，在 macOS、Windows 与 Linux 上驱动多台 iPhone 真机回放 GPX 路测轨迹、注入多径漂移并验证地理围栏。公测期间全功能免费开放。",
      heroCta: "立即免费下载公测版",
      corridorSf: "旧金山高楼峡谷走廊",
      corridorSh: "上海跨江隧道与 GCJ-02 校核",
      corridorTyo: "东京涩谷高密度围栏环线",
      driftLabel: "多径漂移幅度",
      riderUnitLabel: "乘客端 iPhone 16 Pro (WGS-84)",
      driverUnitLabel: "司机端 iPhone 15 (WGS-84)",
      datumShiftLabel: "GCJ-02 / BD-09 坐标系偏移",
      gfStateLabel: "地理围栏断言状态",
      dlHeading: "10 秒极速安装，支持 macOS、Windows 与 Linux",
      dlIntro: "公测期间无需注册账号、无需激活码，开箱自动解锁 Team 团队级全部能力（10 台设备并发、GPX 漂移、隧道断信号、REST 接口与 MCP Server）。",
      copyCmdBtn: "复制安装命令",
      copiedCmdBtn: "已复制！",
      capHeading: "复现真实道路上最难排查的极端定位工况",
      capIntro: "静态单点选位无法暴露出行派单、导航偏航纠偏与运动轨迹平滑中的生产级缺陷。GeoLab 基于确定性物理模型驱动 Apple 官方 DVT 开发者服务，让每一次 QA 回归测试 100% 可复现。",
      capItem1: "可复现高斯多径 GPS 漂移：利用固定随机种子生成米级多径噪声，高压测试卡尔曼滤波与道路吸附算法。",
      capItem2: "隧道与地下车库断信号仿真：在路线中段冻结坐标下发，验证客户端陈旧定位超时恢复与惯性导航回退逻辑。",
      capItem3: "多真机同步集群联调：通过 USB 或局域网 Wi-Fi RPPairing 同时驱动乘客端与骑手/司机端 iPhone 协同移动。",
      capItem4: "亚厘米级中国地图基准校核：实时并排对比 WGS-84、GCJ-02 与 BD-09 三系坐标并精确测算地表米级偏移距离。",
      autoHeading: "无缝接入 CI/CD 流水线与 AI 测试 Agent",
      autoIntro: "既可配合 XCTest、Appium、Maestro 运行无头位置回归测试，也可通过内置标准 MCP Server 让 AI 编程助手直接操控真机验证。",
      tabCli: "无头命令行 CLI",
      tabRest: "REST 自动化接口",
      tabMcp: "AI Agent MCP 服务",
      priceHeading: "Public Beta 公测期间，全档位高级功能 $0 免费开放",
      priceIntro: "在公测收集工程反馈阶段，原 Indie Pro 与 Team 团队版全部功能均免费解锁，无需绑卡或登录即可直接下载使用。",
      betaFreePeriod: "公测期全免",
      betaDownloadBtn: "免费下载公测版",
      starEarlyBirdBtn: "点亮 GitHub Star 免费用",
      customLabel: "按需定制",
      t1Name: "Community 社区版",
      t1Period: "永久免费 (MIT 开源)",
      t1Desc: "适合个人开发日常单点联调与多坐标系精密换算。",
      t1F1: "支持 1 台 USB iOS 真机",
      t1F2: "WGS-84 / GCJ-02 / BD-09 静态注入",
      t1F3: "内置虚拟 QA 沙盒设备预览",
      t1F4: "开源纯 Rust CLI 命令行工具",
      t1Btn: "查看 GitHub 源码",
      t2Name: "Indie Pro 专业版",
      t2Desc: "面向独立 iOS 工程师的完整桌面可视化路测与异常仿真台。",
      t2F1: "最高 3 台 iOS 设备并发 (USB 与 Wi-Fi)",
      t2F2: "GPX / KML / GeoJSON / CSV 轨迹回放",
      t2F3: "高斯 GPS 漂移与隧道断信号仿真",
      t2F4: "macOS / Windows / Linux 桌面工作台",
      t3Name: "Team & QA 团队版",
      t3Desc: "专为移动测试团队打造的多机派单联调与 CI 自动化套件。",
      t3F1: "单节点最高 10 台测试设备并发控制",
      t3F2: "解锁无头 REST API 与 AI MCP Server",
      t3F3: "圆形地理围栏进出断言 JSON 报告导出",
      t3F4: "新 iOS 系统测试版协议优先适配支持",
      t4Name: "Enterprise 企业与 SDK",
      t4Period: "可嵌入核心库",
      t4Desc: "面向云真机平台与车联网测试实验室的可嵌入 Rust / C ABI 核心库。",
      t4F1: "无限制硬件真机池规模",
      t4F2: "提供静态库与标准 C 头文件集成",
      t4F3: "纯内网隔离机房私有部署",
      t4F4: "定制协议集成与企业技术支持",
      t4Btn: "提交定制需求 / 反馈",
      guidesHeading: "iOS 定位研发与自动化测试实战指南",
      guidesIntro: "深入拆解 Apple DVT 协议栈、多坐标系大地测绘纠偏与 AI 自动化测试。",
      g1Title: "无需安装 40 GB Xcode：在 Windows、Linux 与 macOS 上回放 iOS 18+ 真机 GPX 轨迹",
      g1Desc: "详解 CoreDevice、RPPairing 与 RSD 安全隧道如何让 2 MB 纯 Rust 程序直接驱动真机路测。",
      g2Title: "彻底解决 iOS 中国区地图偏移 500 米问题：WGS-84、GCJ-02 与 BD-09 工程校核",
      g2Desc: "为什么国内地图拾取的经纬度注入真机会偏到河里？30 轮不动点迭代反解算法实测。",
      g3Title: "用 AI Agent 与 MCP 协议全自动执行 iOS 真机定位与地理围栏回归测试",
      g3Desc: "把真实测试 iPhone 接入 Cursor、Claude Code 与 GitHub Actions 自托管流水线。",
      compHeading: "专为合法授权的软件研发与质量保障（QA）工程打造",
      compP1: "GeoLab 仅在你自有且显式信任配对的测试设备上调用 Apple 官方开发者模式 DVT LocationSimulation 接口。本软件绝不篡改或注入任何第三方应用二进制文件，亦不打包分发受 Apple 版权保护的开发者磁盘镜像。",
      compP2: "根据我们的《最终用户许可协议（EULA）》，严禁将 GeoLab 用于伪造企业考勤打卡、干扰商业派单平台秩序或任何违反第三方服务条款的用途。",
      footerNote: "基于 Rust 构建的高精度 iOS LBS 测试与路测遥测仿真引擎。当前处于公测免费开放期。",
      footReleases: "版本下载",
      footTerms: "服务条款与 EULA",
      footRefunds: "退款政策",
      footPrivacy: "隐私声明",
      footContact: "联系我们",
      riderCanvasTag: "iPhone 16 Pro · 乘客端",
      driverCanvasTag: "iPhone 15 · 司机端",
      enterAsserted: (who) => `【触发围栏进入】(${who} 已进入边界)`,
      monitoringZone: (z) => `正在监听 ${z}`,
    },
  };

  const INSTALL_CMDS = {
    unix: "curl -fsSL https://fcharles-wy.github.io/vloc/install.sh | sh && geolab studio --open",
    win: "irm https://fcharles-wy.github.io/vloc/install.ps1 | iex; geolab studio --open",
  };

  function detectSiteLang() {
    const q = new URLSearchParams(window.location.search).get("lang");
    if (q === "zh" || q === "en") return q;
    const saved = localStorage.getItem("geolab_lang");
    if (saved === "zh" || saved === "en") return saved;
    return (navigator.language || "").toLowerCase().startsWith("zh") ? "zh" : "en";
  }

  let currentLang = detectSiteLang();

  const header = document.getElementById("siteHeader");
  if (header && !header.classList.contains("legal-header")) {
    const onScroll = () => {
      header.classList.toggle("is-scrolled", window.scrollY > 18);
    };
    window.addEventListener("scroll", onScroll, { passive: true });
    onScroll();
  }

  const SNIPPETS = {
    cli: `# Replay a field-recorded GPX track on physical iOS hardware without installing Xcode
geolab replay ./tracks/embarcadero-pickup.gpx \\
  --speed 13.9 \\
  --jitter 4.5 \\
  --loop`,
    rest: `# Drive multi-device coordinates from pytest, Appium, or GitHub Actions runners
curl -sS -X POST http://127.0.0.1:19527/api/v1/route/start \\
  -H "Content-Type: application/json" \\
  -d '{
    "udids": ["00008130-001A2B3C4D5E", "00008120-009F8E7D6C5B"],
    "name": "Cross-River Tunnel Dropout Suite",
    "speed_mps": 15.0,
    "jitter_meters": 3.5,
    "content": "<gpx version=\\"1.1\\"><trk><trkseg><trkpt lat=\\"31.2397\\" lon=\\"121.4861\\"/><trkpt lat=\\"31.2383\\" lon=\\"121.4979\\"/></trkseg></trk></gpx>"
  }'`,
    mcp: `// Add to Cursor, Claude Code, or Antigravity mcp_config.json
{
  "mcpServers": {
    "geolab-ios-qa": {
      "command": "geolab",
      "args": ["mcp"]
    }
  }
}`,
  };

  function applySiteLanguage(lang) {
    currentLang = lang;
    localStorage.setItem("geolab_lang", lang);
    document.documentElement.lang = lang === "zh" ? "zh-CN" : "en";
    const dict = SITE_I18N[lang] || SITE_I18N.en;
    if (document.getElementById("heroTelemetryCanvas")) {
      document.title = dict.pageTitle;
    }

    const toggle = document.getElementById("siteLangToggle");
    if (toggle) {
      toggle.querySelectorAll("button").forEach((b) => {
        const active = b.dataset.lang === lang;
        b.classList.toggle("is-active", active);
        b.setAttribute("aria-checked", active ? "true" : "false");
      });
    }

    document.querySelectorAll("[data-i18n]").forEach((node) => {
      const k = node.dataset.i18n;
      if (typeof dict[k] === "string") {
        node.textContent = dict[k];
      }
    });

    document.querySelectorAll("[data-lang-block]").forEach((sec) => {
      sec.hidden = sec.dataset.langBlock !== lang;
    });

    if (typeof drawFrame === "function") drawFrame();
  }

  function bindSegmented(id, attr, cb) {
    const wrap = document.getElementById(id);
    if (!wrap) return;
    wrap.querySelectorAll("button").forEach((btn) => {
      btn.addEventListener("click", () => {
        wrap.querySelectorAll("button").forEach((b) => {
          b.classList.remove("is-active");
          if (b.hasAttribute("aria-checked")) b.setAttribute("aria-checked", "false");
          if (b.hasAttribute("aria-selected")) b.setAttribute("aria-selected", "false");
        });
        btn.classList.add("is-active");
        if (btn.hasAttribute("aria-checked")) btn.setAttribute("aria-checked", "true");
        if (btn.hasAttribute("aria-selected")) btn.setAttribute("aria-selected", "true");
        cb(btn.dataset[attr]);
      });
    });
  }

  const langWrap = document.getElementById("siteLangToggle");
  if (langWrap) {
    langWrap.querySelectorAll("button").forEach((b) => {
      b.addEventListener("click", () => applySiteLanguage(b.dataset.lang));
    });
  }

  bindSegmented("installOsTabs", "os", (osKey) => {
    const el = document.getElementById("installCmdText");
    if (el && INSTALL_CMDS[osKey]) el.textContent = INSTALL_CMDS[osKey];
  });

  const copyBtn = document.getElementById("copyInstallCmdBtn");
  if (copyBtn) {
    copyBtn.addEventListener("click", () => {
      const txt = document.getElementById("installCmdText")?.textContent || "";
      navigator.clipboard?.writeText(txt);
      const dict = SITE_I18N[currentLang] || SITE_I18N.en;
      copyBtn.textContent = dict.copiedCmdBtn;
      setTimeout(() => {
        copyBtn.textContent = (SITE_I18N[currentLang] || SITE_I18N.en).copyCmdBtn;
      }, 2000);
    });
  }

  bindSegmented("codeTabs", "snippet", (key) => {
    const el = document.getElementById("codeStageContent");
    if (el && SNIPPETS[key]) el.textContent = SNIPPETS[key];
  });

  // Fetch live GitHub Stars & Release download metrics
  async function loadGitHubTelemetry() {
    try {
      const [repoResp, relResp] = await Promise.all([
        fetch("https://api.github.com/repos/FCharles-Wy/vloc"),
        fetch("https://api.github.com/repos/FCharles-Wy/vloc/releases"),
      ]);
      if (!repoResp.ok || !relResp.ok) return;
      const repo = await repoResp.json();
      const releases = await relResp.json();

      const starBtn = document.getElementById("githubStarNavBtn");
      if (starBtn && typeof repo.stargazers_count === "number") {
        starBtn.textContent =
          repo.stargazers_count > 0
            ? `GitHub ★ ${repo.stargazers_count}`
            : "GitHub ★ Star";
      }

      let totalDownloads = 0;
      let latestTag = "v0.2.0";
      if (Array.isArray(releases) && releases.length > 0) {
        latestTag = releases[0].tag_name || latestTag;
        for (const rel of releases) {
          for (const a of rel.assets || []) {
            totalDownloads += a.download_count || 0;
          }
        }
      }
      const statEl = document.getElementById("releaseStatsText");
      if (statEl) {
        statEl.textContent =
          currentLang === "zh"
            ? `最新发布版本：${latestTag} 公测版 · 累计 GitHub 安装包下载 ${totalDownloads} 次`
            : `Latest release: ${latestTag} Public Beta · ${totalDownloads} total binary downloads on GitHub`;
      }
    } catch (_) {
      // Ignore rate limits silently
    }
  }
  loadGitHubTelemetry();

  const canvas = document.getElementById("heroTelemetryCanvas");
  let drawFrame = null;

  if (canvas) {
    const ctx = canvas.getContext("2d");
    const CORRIDORS = {
      sf: {
        baseLat: 37.7912,
        baseLon: -122.3992,
        datumNoteEn: "0.0 m (North America WGS-84)",
        datumNoteZh: "0.0 m (北美标准 WGS-84)",
        zoneNameEn: "Montgomery 180 m pickup boundary",
        zoneNameZh: "Montgomery 180 m 接驾围栏",
        points: [
          [0.12, 0.24],
          [0.28, 0.36],
          [0.48, 0.52],
          [0.68, 0.64],
          [0.86, 0.78],
        ],
        geofence: [0.56, 0.57, 68],
      },
      shanghai: {
        baseLat: 31.2381,
        baseLon: 121.4935,
        datumNoteEn: "GCJ +462.8 m / BD +1108.4 m vs WGS-84",
        datumNoteZh: "国测局 GCJ +462.8 m / 百度 BD +1108.4 m",
        zoneNameEn: "Lujiazui tunnel portal 220 m boundary",
        zoneNameZh: "陆家嘴隧道出口 220 m 围栏",
        points: [
          [0.14, 0.64],
          [0.32, 0.58],
          [0.52, 0.48],
          [0.72, 0.38],
          [0.88, 0.31],
        ],
        geofence: [0.72, 0.38, 74],
      },
      tokyo: {
        baseLat: 35.6598,
        baseLon: 139.7012,
        datumNoteEn: "0.0 m (APAC WGS-84)",
        datumNoteZh: "0.0 m (亚太标准 WGS-84)",
        zoneNameEn: "Shibuya Jinnan 95 m beacon boundary",
        zoneNameZh: "涩谷神南 95 m 商圈信标围栏",
        points: [
          [0.28, 0.52],
          [0.42, 0.24],
          [0.64, 0.28],
          [0.72, 0.58],
          [0.48, 0.76],
          [0.28, 0.52],
        ],
        geofence: [0.64, 0.28, 60],
      },
    };

    let activeCorridor = "sf";
    let driftMeters = 6;
    let tProgress = 0.18;
    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

    bindSegmented("demoCorridorToggle", "corridor", (key) => {
      if (CORRIDORS[key]) {
        activeCorridor = key;
        drawFrame();
      }
    });

    const driftInput = document.getElementById("demoDriftRange");
    if (driftInput) {
      driftInput.addEventListener("input", (e) => {
        driftMeters = parseInt(e.target.value, 10) || 0;
        const lbl = document.getElementById("demoDriftReadout");
        if (lbl) lbl.textContent = `${driftMeters} m`;
        drawFrame();
      });
    }

    function samplePolyline(pts, u) {
      const n = pts.length - 1;
      const scaled = (((u % 1) + 1) % 1) * n;
      const idx = Math.min(n - 1, Math.floor(scaled));
      const frac = scaled - idx;
      const a = pts[idx];
      const b = pts[idx + 1];
      return [a[0] + (b[0] - a[0]) * frac, a[1] + (b[1] - a[1]) * frac];
    }

    drawFrame = () => {
      const w = canvas.clientWidth;
      const h = canvas.clientHeight;
      if (w <= 0 || h <= 0) return;

      const dict = SITE_I18N[currentLang] || SITE_I18N.en;
      const cfg = CORRIDORS[activeCorridor];
      ctx.fillStyle = "#081421";
      ctx.fillRect(0, 0, w, h);

      ctx.strokeStyle = "rgba(148, 179, 211, 0.1)";
      ctx.lineWidth = 1;
      ctx.beginPath();
      for (let x = 48; x < w; x += 56) {
        ctx.moveTo(x, 0);
        ctx.lineTo(x, h);
      }
      for (let y = 40; y < h; y += 56) {
        ctx.moveTo(0, y);
        ctx.lineTo(w, y);
      }
      ctx.stroke();

      const [gfx, gfy, gfr] = [cfg.geofence[0] * w, cfg.geofence[1] * h, cfg.geofence[2]];
      const [rxNorm, ryNorm] = samplePolyline(cfg.points, tProgress);
      const [dxNorm, dyNorm] = samplePolyline(cfg.points, (tProgress + 0.42) % 1);

      const jitterPx = driftMeters * 0.9;
      const rScreenX = rxNorm * w + Math.sin(tProgress * 41) * jitterPx;
      const rScreenY = ryNorm * h + Math.cos(tProgress * 37) * jitterPx;
      const dScreenX = dxNorm * w + Math.cos(tProgress * 29) * (jitterPx * 0.7);
      const dScreenY = dyNorm * h + Math.sin(tProgress * 31) * (jitterPx * 0.7);

      const riderInside = Math.hypot(rScreenX - gfx, rScreenY - gfy) <= gfr;
      const driverInside = Math.hypot(dScreenX - gfx, dScreenY - gfy) <= gfr;
      const anyInside = riderInside || driverInside;

      ctx.save();
      ctx.beginPath();
      ctx.arc(gfx, gfy, gfr, 0, Math.PI * 2);
      ctx.fillStyle = anyInside ? "rgba(20, 184, 102, 0.18)" : "rgba(26, 102, 255, 0.12)";
      ctx.fill();
      ctx.setLineDash([6, 4]);
      ctx.lineWidth = 1.75;
      ctx.strokeStyle = anyInside ? "#22c55e" : "#3b82f6";
      ctx.stroke();
      ctx.restore();

      ctx.save();
      ctx.beginPath();
      cfg.points.forEach(([px, py], i) => {
        if (i === 0) ctx.moveTo(px * w, py * h);
        else ctx.lineTo(px * w, py * h);
      });
      ctx.strokeStyle = "rgba(226, 232, 240, 0.35)";
      ctx.lineWidth = 2.5;
      ctx.setLineDash([8, 6]);
      ctx.stroke();
      ctx.restore();

      cfg.points.forEach(([px, py]) => {
        ctx.fillStyle = "#1e3a5f";
        ctx.strokeStyle = "#93c5fd";
        ctx.lineWidth = 1.5;
        ctx.beginPath();
        ctx.arc(px * w, py * h, 4, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();
      });

      const drawUnit = (sx, sy, color, label) => {
        if (driftMeters > 0) {
          ctx.beginPath();
          ctx.arc(sx, sy, driftMeters * 1.45 + 8, 0, Math.PI * 2);
          ctx.fillStyle = "rgba(245, 158, 11, 0.12)";
          ctx.fill();
          ctx.strokeStyle = "rgba(245, 158, 11, 0.42)";
          ctx.lineWidth = 1;
          ctx.stroke();
        }
        ctx.beginPath();
        ctx.arc(sx, sy, 7.5, 0, Math.PI * 2);
        ctx.fillStyle = color;
        ctx.fill();
        ctx.lineWidth = 2;
        ctx.strokeStyle = "#ffffff";
        ctx.stroke();

        ctx.font = "600 12px 'Plus Jakarta Sans', sans-serif";
        const tw = ctx.measureText(label).width;
        const tx = sx + 13 + tw > w - 10 ? Math.max(8, sx - 13 - tw) : sx + 13;
        ctx.fillStyle = "#f8fafc";
        ctx.fillText(label, tx, sy + 4);
      };

      drawUnit(rScreenX, rScreenY, "#1a66ff", dict.riderCanvasTag);
      drawUnit(dScreenX, dScreenY, "#10b981", dict.driverCanvasTag);

      const riderLat = cfg.baseLat + (0.5 - ryNorm) * 0.014;
      const riderLon = cfg.baseLon + (rxNorm - 0.5) * 0.018;
      const driverLat = cfg.baseLat + (0.5 - dyNorm) * 0.014;
      const driverLon = cfg.baseLon + (dxNorm - 0.5) * 0.018;

      const rEl = document.getElementById("demoRiderCoord");
      const dEl = document.getElementById("demoDriverCoord");
      const offEl = document.getElementById("demoDatumOffset");
      const gfEl = document.getElementById("demoGeofenceState");
      if (rEl) rEl.textContent = `${riderLat.toFixed(6)}, ${riderLon.toFixed(6)}`;
      if (dEl) dEl.textContent = `${driverLat.toFixed(6)}, ${driverLon.toFixed(6)}`;
      if (offEl) offEl.textContent = currentLang === "zh" ? cfg.datumNoteZh : cfg.datumNoteEn;
      if (gfEl) {
        const who = riderInside
          ? currentLang === "zh" ? "乘客端" : "Rider"
          : currentLang === "zh" ? "司机端" : "Driver";
        const zName = currentLang === "zh" ? cfg.zoneNameZh : cfg.zoneNameEn;
        gfEl.textContent = anyInside ? dict.enterAsserted(who) : dict.monitoringZone(zName);
      }
    };

    const resize = () => {
      const dpr = window.devicePixelRatio || 1;
      const w = canvas.clientWidth;
      const h = canvas.clientHeight;
      canvas.width = Math.max(1, Math.floor(w * dpr));
      canvas.height = Math.max(1, Math.floor(h * dpr));
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      drawFrame();
    };

    window.addEventListener("resize", resize);
    resize();

    if (!reducedMotion) {
      let lastTs = performance.now();
      const tick = (now) => {
        const dt = (now - lastTs) / 1000;
        lastTs = now;
        tProgress = (tProgress + dt * 0.065) % 1;
        drawFrame();
        requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    }
  }

  applySiteLanguage(currentLang);
})();
