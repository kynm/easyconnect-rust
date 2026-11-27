<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'

const sub = ref<any | null>(null)
const packages = ref<any[]>([])
const msg = ref<string | null>(null)
const error = ref('')
const busy = ref(false)
const orders = ref<Order[]>([])
const checkout = ref<OrderDetail | null>(null)

interface Order {
  public_id: string
  order_code: string
  package_name: string
  amount_due: string
  order_status: string
}

interface OrderDetail {
  order: Order
  can_cancel: boolean
  payment: {
    bank_name: string
    account_number: string
    account_holder: string
    transfer_reference: string
    amount: string
    qr_url: string
  } | null
  receipt: { receipt_number: string; service_name: string; amount: string; confirmed_at: string } | null
}

const money = new Intl.NumberFormat('vi-VN', { style: 'currency', currency: 'VND' })

async function load() {
  const [s, p, history] = await Promise.all([
    apiRequest('/api/v1/subscription'),
    apiRequest<any[]>('/api/v1/packages'),
    apiRequest<Order[]>('/api/v1/orders')
  ])
  sub.value = s
  packages.value = p
  orders.value = history
}

function reportError(cause: unknown) {
  error.value = cause instanceof Error ? cause.message : 'Không thể xử lý đơn.'
}

onMounted(() => load().catch(reportError))

async function openOrder(id: string) {
  error.value = ''
  try {
    checkout.value = await apiRequest<OrderDetail>(`/api/v1/orders/${encodeURIComponent(id)}`)
  } catch (cause) {
    reportError(cause)
  }
}

async function orderPackage(code: string) {
  if (busy.value) return
  busy.value = true
  error.value = ''
  try {
    const created = await apiRequest<Order>('/api/v1/orders', {
      method: 'POST', body: JSON.stringify({ package_code: code })
    })
    await openOrder(created.public_id)
    await load()
    msg.value = 'Đơn hàng đang chờ xác nhận thanh toán.'
  } catch (cause) {
    reportError(cause)
  } finally {
    busy.value = false
  }
}

async function cancelOrder(id: string) {
  if (busy.value) return
  busy.value = true
  error.value = ''
  try {
    await apiRequest(`/api/v1/orders/${encodeURIComponent(id)}/cancel`, { method: 'POST' })
    await openOrder(id)
    await load()
    msg.value = 'Đã hủy đơn chưa thanh toán.'
  } catch (cause) {
    reportError(cause)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-6">
      <h1 class="text-2xl font-extrabold text-slate-900">Gói dịch vụ &amp; Hạn mức lớp học</h1>
      <div v-if="msg" class="rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-800">{{ msg }}</div>
      <p v-if="error" role="alert" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-800">{{ error }}</p>

      <div v-if="sub" class="ec-banner-gradient rounded-2xl p-6">
        <p class="text-xs font-semibold uppercase text-blue-700">Gói hiện tại</p>
        <h2 class="mt-1 text-2xl font-extrabold text-slate-900">{{ sub.package_name }} ({{ sub.status }})</h2>
        <p class="mt-2 text-sm text-slate-700">
          Lớp đang hoạt động: <strong>{{ sub.active_classes_count }} / {{ sub.max_active_classes ?? 'Không giới hạn' }}</strong> ·
          Dung lượng đã dùng: <strong>{{ Math.round(sub.storage_used_bytes / 1024) }} KB</strong>
        </p>
      </div>

      <div class="grid grid-cols-1 gap-5 md:grid-cols-3">
        <article v-for="pkg in packages" :key="pkg.code" class="flex flex-col justify-between rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
          <div>
            <h3 class="text-lg font-extrabold text-slate-900">{{ pkg.name }}</h3>
            <p class="mt-2 text-2xl font-extrabold text-blue-600">
              {{ Number(pkg.price_year) === 0 ? 'Miễn phí' : `${Number(pkg.price_year).toLocaleString('vi-VN')}₫/năm` }}
            </p>
            <p class="mt-2 text-xs text-slate-600">{{ pkg.description || `Tối đa ${pkg.max_active_classes ?? '∞'} lớp hoạt động` }}</p>
          </div>
          <button v-if="Number(pkg.price_year) > 0" type="button" :disabled="busy"
            class="mt-5 min-h-[44px] w-full rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700" @click="orderPackage(pkg.code)">
            {{ pkg.code === sub?.package_code ? 'Gia hạn' : 'Chọn gói' }}
          </button>
        </article>
      </div>

      <section v-if="checkout" class="space-y-3 rounded-xl border bg-white p-5">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <h2 class="font-bold">Đơn {{ checkout.order.order_code }}</h2>
          <button type="button" class="min-h-[44px] px-2 text-sm" @click="checkout = null">Đóng chi tiết</button>
        </div>
        <p class="text-sm">{{ checkout.order.package_name }} · {{ money.format(Number(checkout.order.amount_due)) }} · {{ checkout.order.order_status }}</p>
        <div v-if="checkout.payment" class="flex flex-wrap items-start gap-4">
          <img :src="checkout.payment.qr_url" alt="Mã VietQR chuyển khoản cho đơn hàng" referrerpolicy="no-referrer" width="200" height="200" class="h-auto max-w-full rounded-lg border" />
          <dl class="grid gap-1 text-sm">
            <dt class="font-semibold">Ngân hàng</dt><dd>{{ checkout.payment.bank_name }}</dd>
            <dt class="font-semibold">Số tài khoản</dt><dd>{{ checkout.payment.account_number }}</dd>
            <dt class="font-semibold">Chủ tài khoản</dt><dd>{{ checkout.payment.account_holder }}</dd>
            <dt class="font-semibold">Số tiền chuyển khoản</dt><dd>{{ money.format(Number(checkout.payment.amount)) }}</dd>
            <dt class="font-semibold">Nội dung chuyển khoản</dt><dd>{{ checkout.payment.transfer_reference }}</dd>
          </dl>
        </div>
        <p v-else-if="checkout.can_cancel" class="text-sm text-slate-600">Chưa có thông tin VietQR cho môi trường này.</p>
        <div v-if="checkout.receipt" class="space-y-1 rounded-lg bg-emerald-50 p-3 text-sm">
          <p class="font-semibold">Phiếu thu {{ checkout.receipt.receipt_number }}</p>
          <p>{{ checkout.receipt.service_name }} · {{ money.format(Number(checkout.receipt.amount)) }}</p>
          <p>Xác nhận {{ new Date(checkout.receipt.confirmed_at).toLocaleString('vi-VN') }}</p>
        </div>
        <button v-if="checkout.can_cancel" type="button" :disabled="busy" class="min-h-[44px] rounded-lg border px-3 text-sm"
          @click="cancelOrder(checkout.order.public_id)">Hủy đơn chưa thanh toán</button>
      </section>

      <section class="space-y-2 rounded-xl border bg-white p-5">
        <h2 class="font-bold">Lịch sử đơn hàng</h2>
        <p v-if="!orders.length" class="text-sm text-slate-600">Chưa có đơn hàng.</p>
        <article v-for="order in orders" :key="order.public_id" class="flex flex-wrap items-center justify-between gap-2 border-t pt-2 text-sm">
          <p>{{ order.order_code }} · {{ order.package_name }} · {{ order.order_status }}</p>
          <button type="button" class="min-h-[44px] px-2 font-semibold text-blue-700" @click="openOrder(order.public_id)">Xem đơn</button>
        </article>
      </section>
    </div>
  </AppShell>
</template>
