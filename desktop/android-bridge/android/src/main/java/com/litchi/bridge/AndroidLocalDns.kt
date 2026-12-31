package com.litchi.bridge

import android.net.DnsResolver
import android.net.Network
import android.os.Build
import android.os.CancellationSignal
import android.system.OsConstants
import androidx.annotation.RequiresApi
import io.nekohasekai.libbox.ExchangeContext
import io.nekohasekai.libbox.LocalDNSTransport
import java.net.Inet4Address
import java.net.Inet6Address
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executor
import java.util.concurrent.TimeUnit

/** Resolve through the actual outside network, never Android's active VPN DNS.
 * On API 29+ Android supplies raw DNS support, including TXT/MX. On older
 * devices the platform's network-scoped A/AAAA lookup remains available.
 */
internal class AndroidLocalDns(private val physicalNetwork: () -> Network?) : LocalDNSTransport {
    override fun raw(): Boolean = Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q

    override fun lookup(context: ExchangeContext, network: String, domain: String) {
        val outside = physicalNetwork() ?: run { context.errnoCode(OsConstants.ENETUNREACH); return }
        try {
            val addresses = outside.getAllByName(domain.trimEnd('.')).filter {
                when (network) {
                    "ip4" -> it is Inet4Address
                    "ip6" -> it is Inet6Address
                    else -> false
                }
            }.mapNotNull { it.hostAddress?.substringBefore('%') }
            if (addresses.isEmpty()) context.errorCode(3) else context.success(addresses.joinToString("\n"))
        } catch (_: Exception) { context.errnoCode(OsConstants.EIO) }
    }

    override fun exchange(context: ExchangeContext, message: ByteArray) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) {
            context.errnoCode(OsConstants.ENOTSUP)
            return
        }
        val outside = physicalNetwork() ?: run { context.errnoCode(OsConstants.ENETUNREACH); return }
        rawExchange(context, outside, message)
    }

    @RequiresApi(Build.VERSION_CODES.Q)
    private fun rawExchange(context: ExchangeContext, outside: Network, message: ByteArray) {
        val latch = CountDownLatch(1)
        val signal = CancellationSignal()
        var answer: ByteArray? = null
        var failed = false
        try {
            context.onCancel { signal.cancel() }
            DnsResolver.getInstance().rawQuery(outside, message, DnsResolver.FLAG_EMPTY,
                Executor { task -> task.run() }, signal, object : DnsResolver.Callback<ByteArray> {
                    override fun onAnswer(result: ByteArray, rcode: Int) {
                        answer = result
                        latch.countDown()
                    }
                    override fun onError(error: DnsResolver.DnsException) {
                        failed = true
                        latch.countDown()
                    }
                })
            if (!latch.await(8, TimeUnit.SECONDS)) {
                signal.cancel()
                context.errnoCode(OsConstants.ETIMEDOUT)
            } else if (failed || answer == null) {
                context.errnoCode(OsConstants.EIO)
            } else {
                // The raw response already contains DNS RCODE and full records;
                // do not transform NXDOMAIN into fake successful IP answers.
                context.rawSuccess(answer!!)
            }
        } catch (_: Exception) {
            signal.cancel()
            context.errnoCode(OsConstants.EIO)
        }
    }
}
