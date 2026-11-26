export type InstallGuide = 'android-chrome' | 'android-samsung' | 'android-other' | 'ios-safari' | 'ios-other' | 'desktop'

interface BrowserInstallPrompt extends Event {
  prompt(): Promise<void>
  userChoice: Promise<{ outcome: 'accepted' | 'dismissed' }>
}

interface DeviceHints {
  mobile: boolean
  brands: { brand: string }[]
  getHighEntropyValues?(keys: string[]): Promise<{ model?: string }>
}

const browserNavigator = navigator as Navigator & { standalone?: boolean; userAgentData?: DeviceHints }
let installPrompt: BrowserInstallPrompt | null = null

window.addEventListener('beforeinstallprompt', event => {
  event.preventDefault()
  installPrompt = event as BrowserInstallPrompt
  window.dispatchEvent(new Event('easyconnect:can-install'))
})

window.addEventListener('appinstalled', () => {
  installPrompt = null
})

export function hasInstallPrompt() {
  return installPrompt !== null
}

export async function promptPwaInstall() {
  const prompt = installPrompt
  installPrompt = null
  if (!prompt) return 'unavailable'
  await prompt.prompt()
  return (await prompt.userChoice).outcome
}

export function detectDeviceSync() {
    const ua = navigator.userAgent
    const uaData = browserNavigator.userAgentData
    const platform = navigator.platform || ''
    const maxTouchPoints = navigator.maxTouchPoints || 0

    // 1. Operating System
    let os = 'other'
    const isIPad = (platform === 'MacIntel' && maxTouchPoints > 1) || /iPad/i.test(ua)
    const isIPhone = /(iPhone|iPod)/i.test(ua)
    const isAndroid = /Android/i.test(ua)
    const isWindows = /Windows NT/i.test(ua)
    const isMac = /Macintosh|Mac OS X/i.test(ua) && !isIPad
    const isLinux = /Linux/i.test(ua) && !isAndroid

    if (isIPad) {
        os = 'ipados'
    } else if (isIPhone) {
        os = 'ios'
    } else if (isAndroid) {
        os = 'android'
    } else if (isWindows) {
        os = 'windows'
    } else if (isMac) {
        os = 'macos'
    } else if (isLinux) {
        os = 'linux'
    }

    // 2. Device Type
    let deviceType = 'desktop'
    if (isIPad || (/Android/i.test(ua) && !/Mobile/i.test(ua))) {
        deviceType = 'tablet'
    } else if (isIPhone || (/Android/i.test(ua) && /Mobile/i.test(ua))) {
        deviceType = 'mobile'
    } else if (uaData && uaData.mobile) {
        deviceType = 'mobile'
    } else if (maxTouchPoints > 1 && (isAndroid || isIPhone || isIPad)) {
        deviceType = 'mobile'
    }

    // 3. Browser
    let browser = 'other'
    const isSamsungBrowser = /SamsungBrowser\/([0-9.]+)/i.test(ua)
    const isCocCoc = /coc_coc_browser|coc_coc/i.test(ua)
    const isEdge = /EdgA?\/|EdgiOS\//i.test(ua)
    const isOpera = /OPR\/|OPT\/|Opera/i.test(ua)
    const isZalo = /Zalo/i.test(ua)
    const isInApp = /FBAN|FBAV|Instagram|Line|Twitter|MicroMessenger/i.test(ua) || isZalo
    const isFirefox = /Firefox\/|FxiOS\//i.test(ua)
    const isChrome = (/Chrome\/|CriOS\//i.test(ua)) && !isSamsungBrowser && !isCocCoc && !isEdge && !isOpera
    const isSafari = (/Safari\//i.test(ua)) && !isChrome && !isSamsungBrowser && !isCocCoc && !isEdge && !isOpera && !isFirefox && !isInApp

    if (isSamsungBrowser) {
        browser = 'samsung'
    } else if (isCocCoc) {
        browser = 'coccoc'
    } else if (isEdge) {
        browser = 'edge'
    } else if (isOpera) {
        browser = 'opera'
    } else if (isZalo) {
        browser = 'zalo'
    } else if (isInApp) {
        browser = 'inapp'
    } else if (isFirefox) {
        browser = 'firefox'
    } else if (isChrome) {
        browser = 'chrome'
    } else if (isSafari) {
        browser = 'safari'
    }

    if (uaData && Array.isArray(uaData.brands) && browser === 'other') {
        const brandNames = uaData.brands.map(function (b) { return b.brand.toLowerCase(); })
        if (brandNames.some(function (b) { return b.indexOf('samsung') !== -1; })) browser = 'samsung'
        else if (brandNames.some(function (b) { return b.indexOf('edge') !== -1; })) browser = 'edge'
        else if (brandNames.some(function (b) { return b.indexOf('opera') !== -1; })) browser = 'opera'
        else if (brandNames.some(function (b) { return b.indexOf('chrome') !== -1 || b.indexOf('chromium') !== -1; })) browser = 'chrome'
    }

    // 4. Device Brand
    let brand = null
    if (isIPhone || isIPad || isMac) {
        brand = 'Apple'
    } else if (/(Samsung|SM-[A-Z0-9]+|GT-[A-Z0-9]+)/i.test(ua) || browser === 'samsung') {
        brand = 'Samsung'
    } else if (/(Xiaomi|Redmi|POCO|Mi\s[0-9]|2[0-9]{6}[A-Z]+|M2[0-9]{7}[A-Z]+)/i.test(ua)) {
        brand = 'Xiaomi'
    } else if (/(OPPO|Realme|OnePlus|CPH[0-9]+|RMX[0-9]+)/i.test(ua)) {
        brand = 'OPPO'
    } else if (/(vivo|iQOO|V2[0-9]{3}[A-Z]*)/i.test(ua)) {
        brand = 'vivo'
    } else if (/Pixel/i.test(ua)) {
        brand = 'Google Pixel'
    }

    // 5. Standalone / Display Mode
    let isStandalone = false
    let displayMode = 'browser_tab'
    if (window.matchMedia && window.matchMedia('(display-mode: standalone)').matches) {
        isStandalone = true
        displayMode = 'standalone'
    } else if (window.navigator && browserNavigator.standalone === true) {
        isStandalone = true
        displayMode = 'standalone'
    } else if (window.matchMedia && window.matchMedia('(display-mode: fullscreen)').matches) {
        isStandalone = true
        displayMode = 'fullscreen'
    } else if (document.referrer && document.referrer.indexOf('android-app://') !== -1) {
        isStandalone = true
        displayMode = 'standalone'
    }

    // 6. Recommended Guide ID
    let recommendedGuide: InstallGuide = 'android-chrome'
    if (os === 'ios' || os === 'ipados') {
        if (browser === 'safari') {
            recommendedGuide = 'ios-safari'
        } else {
            recommendedGuide = 'ios-other'
        }
    } else if (os === 'android') {
        if (browser === 'samsung') {
            recommendedGuide = 'android-samsung'
        } else if (browser === 'chrome') {
            recommendedGuide = 'android-chrome'
        } else {
            recommendedGuide = 'android-other'
        }
    } else if (os === 'windows' || os === 'macos' || os === 'linux') {
        recommendedGuide = 'desktop'
    }

    const osLabels: Record<string, string> = {
        android: 'Android',
        ios: 'iOS (iPhone)',
        ipados: 'iPadOS',
        windows: 'Windows',
        macos: 'macOS',
        linux: 'Linux',
        other: 'Hệ điều hành khác'
    }

    const browserLabels: Record<string, string> = {
        chrome: 'Google Chrome',
        safari: 'Apple Safari',
        samsung: 'Samsung Internet',
        edge: 'Microsoft Edge',
        firefox: 'Mozilla Firefox',
        opera: 'Opera',
        coccoc: 'Cốc Cốc',
        zalo: 'Trình duyệt Zalo',
        inapp: 'Trình duyệt In-App',
        other: 'Trình duyệt web'
    }

    let displayName = ''
    if (brand && brand !== 'Apple') {
        displayName += brand + ' '
    } else if (os === 'ios') {
        displayName += 'iPhone '
    } else if (os === 'ipados') {
        displayName += 'iPad '
    } else if (os === 'windows') {
        displayName += 'Máy tính Windows '
    } else if (os === 'macos') {
        displayName += 'Máy tính Mac '
    }

    if (os === 'android' && displayName.indexOf('Android') === -1) {
        displayName += 'Android '
    }

    const browserNameShort = browserLabels[browser] || 'Trình duyệt'
    displayName = (displayName.trim()) + ' – ' + browserNameShort

    let summaryMessage = ''
    if (os === 'android') {
        if (browser === 'chrome') {
            summaryMessage = (brand ? (brand + ' – ') : '') + 'Bạn đang sử dụng điện thoại Android với trình duyệt Chrome. Hãy thực hiện các bước dưới đây để thêm EasyConnect vào màn hình chính.'
        } else if (browser === 'samsung') {
            summaryMessage = 'Bạn đang sử dụng trình duyệt Samsung Internet trên thiết bị Android. Hãy làm theo các bước bên dưới để thêm EasyConnect ra màn hình Chờ.'
        } else {
            summaryMessage = 'Bạn đang sử dụng trình duyệt ' + browserNameShort + ' trên Android. Hãy thực hiện các bước hướng dẫn bên dưới để thêm EasyConnect vào màn hình chính.'
        }
    } else if (os === 'ios' || os === 'ipados') {
        if (browser === 'safari') {
            summaryMessage = 'Bạn đang sử dụng ' + (os === 'ipados' ? 'iPad' : 'iPhone') + ' với trình duyệt Safari. Chỉ cần một vài thao tác để thêm EasyConnect vào màn hình chính.'
        } else {
            summaryMessage = 'Bạn đang sử dụng ' + browserNameShort + ' trên ' + (os === 'ipados' ? 'iPad' : 'iPhone') + '. Hãy làm theo hướng dẫn tương ứng với trình duyệt của bạn hoặc mở EasyConnect bằng Safari để sử dụng quy trình chuẩn Safari.'
        }
    } else if (os === 'windows' || os === 'macos' || os === 'linux') {
        summaryMessage = 'Bạn đang sử dụng ' + (os === 'windows' ? 'máy tính Windows' : (os === 'macos' ? 'máy tính Mac' : 'máy tính')) + '. Bạn có thể tiếp tục sử dụng EasyConnect trên trình duyệt hoặc xem hướng dẫn cài đặt dành cho điện thoại bên dưới.'
    } else {
        summaryMessage = 'Hệ thống đã chọn hướng dẫn cài đặt thông dụng nhất. Bạn có thể chọn loại thiết bị của mình để xem hướng dẫn chi tiết.'
    }

    return {
        deviceType: deviceType,
        os: os,
        osLabel: osLabels[os] || os,
        browser: browser,
        browserLabel: browserLabels[browser] || browser,
        brand: brand,
        displayName: displayName,
        displayMode: displayMode,
        isStandalone: isStandalone,
        recommendedGuide: recommendedGuide,
        summaryMessage: summaryMessage,
        canInstallPrompt: Boolean(installPrompt)
    }
}

export async function detectDevice() {
    const result = detectDeviceSync()
    if (browserNavigator.userAgentData && typeof browserNavigator.userAgentData.getHighEntropyValues === 'function') {
        try {
            const hints = await browserNavigator.userAgentData.getHighEntropyValues(['model', 'platformVersion'])
            if (hints.model) {
                const model = hints.model
                if (/SM-[A-Z0-9]+/i.test(model) && !result.brand) {
                    result.brand = 'Samsung'
                    result.displayName = 'Samsung Android – ' + result.browserLabel
                } else if (/Pixel/i.test(model) && !result.brand) {
                    result.brand = 'Google Pixel'
                    result.displayName = 'Google Pixel – ' + result.browserLabel
                }
            }
        } catch (_) {}
    }
    result.canInstallPrompt = Boolean(installPrompt)
    return result
}
