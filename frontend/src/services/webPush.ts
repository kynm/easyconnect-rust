import { apiRequest } from './api'

interface PushConfig {
  enabled: boolean
  vapid_public_key: string | null
}

const ownerKey = 'easyconnect-web-push-user'

export function supportsWebPush() {
  return window.isSecureContext && 'Notification' in window && 'serviceWorker' in navigator && 'PushManager' in window
}

function keyBytes(encoded: string) {
  const padded = encoded.replaceAll('-', '+').replaceAll('_', '/').padEnd(Math.ceil(encoded.length / 4) * 4, '=')
  return Uint8Array.from(atob(padded), character => character.charCodeAt(0))
}

export async function getPushSettings(userId: string) {
  if (!supportsWebPush()) return { available: false, registered: false }
  const config = await apiRequest<PushConfig>('/api/v1/notifications/push-config')
  const registration = await navigator.serviceWorker.getRegistration()
  const subscription = await registration?.pushManager.getSubscription()
  return {
    available: config.enabled,
    registered: !!subscription && localStorage.getItem(ownerKey) === userId,
  }
}

export async function enableWebPush(userId: string) {
  const permission = await Notification.requestPermission()
  if (permission !== 'granted') throw new Error('Trình duyệt chưa cấp quyền gửi thông báo.')
  const config = await apiRequest<PushConfig>('/api/v1/notifications/push-config')
  if (!config.enabled || !config.vapid_public_key) throw new Error('Thông báo trình duyệt chưa được cấu hình.')
  const registration = await navigator.serviceWorker.getRegistration()
  if (!registration) throw new Error('Hãy tải lại trang để kích hoạt thông báo trình duyệt.')
  const { pushManager } = await navigator.serviceWorker.ready
  const old = await pushManager.getSubscription()
  const publicKey = keyBytes(config.vapid_public_key)
  const oldKey = old?.options.applicationServerKey
  const sameKey = oldKey && new Uint8Array(oldKey).length === publicKey.length
    && new Uint8Array(oldKey).every((byte, index) => byte === publicKey[index])
  if (old && !sameKey) {
    await apiRequest('/api/v1/notifications/push-unsubscribe', { method: 'POST', body: JSON.stringify({ endpoint: old.endpoint }) })
    await old.unsubscribe()
  }
  const subscription = old && sameKey ? old : await pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: publicKey })
  try {
    const serialized = subscription.toJSON()
    await apiRequest('/api/v1/notifications/push-subscribe', {
      method: 'POST',
      body: JSON.stringify({
        endpoint: subscription.endpoint,
        public_key: serialized.keys?.p256dh,
        auth_token: serialized.keys?.auth,
        content_encoding: PushManager.supportedContentEncodings?.includes('aes128gcm') === false ? 'aesgcm' : 'aes128gcm',
      }),
    })
    localStorage.setItem(ownerKey, userId)
  } catch (cause) {
    if (subscription !== old) await subscription.unsubscribe().catch(() => {})
    throw cause
  }
}

export async function disableWebPush(userId: string) {
  if (!supportsWebPush() || localStorage.getItem(ownerKey) !== userId) return
  const registration = await navigator.serviceWorker.getRegistration()
  const subscription = await registration?.pushManager.getSubscription()
  if (subscription) {
    await apiRequest('/api/v1/notifications/push-unsubscribe', {
      method: 'POST',
      body: JSON.stringify({ endpoint: subscription.endpoint }),
    })
    await subscription.unsubscribe()
  }
  localStorage.removeItem(ownerKey)
}
