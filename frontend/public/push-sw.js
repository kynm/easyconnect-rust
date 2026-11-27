self.addEventListener('push', event => {
  let tag = 'easyconnect-notification'
  try {
    const payload = event.data?.json()
    if (typeof payload?.tag === 'string' && /^[0-9A-HJKMNP-TV-Z]{26}$/.test(payload.tag)) tag = payload.tag
  } catch {
    // An empty or legacy payload still opens the authenticated workspace.
  }
  event.waitUntil(self.registration.showNotification('EasyConnect', {
    body: 'Bạn có thông báo mới.',
    tag,
  }))
})

self.addEventListener('notificationclick', event => {
  event.notification.close()
  event.waitUntil(self.clients.openWindow('/app'))
})
