package com.litchi.bridge

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import android.os.Build
import android.system.OsConstants
import io.nekohasekai.libbox.ConnectionOwner
import io.nekohasekai.libbox.InterfaceUpdateListener
import io.nekohasekai.libbox.Libbox
import io.nekohasekai.libbox.LocalDNSTransport
import io.nekohasekai.libbox.NetworkInterfaceIterator
import io.nekohasekai.libbox.Notification
import io.nekohasekai.libbox.PlatformInterface
import io.nekohasekai.libbox.StringIterator
import io.nekohasekai.libbox.TunOptions
import io.nekohasekai.libbox.WIFIState
import java.net.NetworkInterface
import io.nekohasekai.libbox.NetworkInterface as BoxNetworkInterface

internal class AndroidSingBoxPlatform(private val context: Context) : PlatformInterface {
    @Volatile
    private var vpnService: LitchiVpnService? = null
    @Volatile private var coreOnly = false
    private val connectivity = context.getSystemService(ConnectivityManager::class.java)
    @Volatile private var monitorListener: InterfaceUpdateListener? = null
    private var monitorRegistered = false
    @Volatile private var bestNetwork: Network? = null
    private var lastNetworkKey: String? = null

    private val networkCallback = object : ConnectivityManager.NetworkCallback() {
        override fun onAvailable(network: Network) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) bestNetwork = network
            publishDefaultNetwork(physicalNetwork())
        }
        override fun onCapabilitiesChanged(network: Network, capabilities: NetworkCapabilities) =
            publishDefaultNetwork(physicalNetwork())
        override fun onLinkPropertiesChanged(network: Network, properties: android.net.LinkProperties) =
            publishDefaultNetwork(physicalNetwork())
        override fun onLost(network: Network) {
            if (bestNetwork == network) bestNetwork = null
            publishDefaultNetwork(physicalNetwork())
        }
    }

    fun attachVpn(service: LitchiVpnService?, allowCoreOnly: Boolean = false) {
        coreOnly = allowCoreOnly
        vpnService = service
    }

    private val localDns = AndroidLocalDns(::physicalNetwork)
    override fun localDNSTransport(): LocalDNSTransport = localDns

    override fun usePlatformAutoDetectInterfaceControl(): Boolean = !coreOnly

    override fun autoDetectInterfaceControl(fd: Int) {
        if (!coreOnly && vpnService?.protect(fd) != true) error("android: failed to protect socket")
    }

    override fun openTun(options: TunOptions): Int =
        vpnService?.openTunForSingBox(options) ?: error("android: VPN service is unavailable")

    override fun useProcFS(): Boolean = Build.VERSION.SDK_INT < Build.VERSION_CODES.Q

    override fun findConnectionOwner(
        ipProtocol: Int,
        sourceAddress: String,
        sourcePort: Int,
        destinationAddress: String,
        destinationPort: Int,
    ): ConnectionOwner = error("android: connection owner lookup is unavailable")

    override fun startDefaultInterfaceMonitor(listener: InterfaceUpdateListener) {
        monitorListener = listener
        if (!monitorRegistered) {
            val request = NetworkRequest.Builder()
                .addCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)
                .addCapability(NetworkCapabilities.NET_CAPABILITY_NOT_VPN).build()
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                connectivity.registerBestMatchingNetworkCallback(request, networkCallback, android.os.Handler(android.os.Looper.getMainLooper()))
            } else connectivity.registerNetworkCallback(request, networkCallback)
            monitorRegistered = true
        }
        publishDefaultNetwork(physicalNetwork())
    }

    override fun closeDefaultInterfaceMonitor(listener: InterfaceUpdateListener) {
        if (monitorListener === listener) monitorListener = null
        if (monitorRegistered) {
            runCatching { connectivity.unregisterNetworkCallback(networkCallback) }
            monitorRegistered = false
        }
    }

    override fun getInterfaces(): NetworkInterfaceIterator {
        val result = mutableListOf<BoxNetworkInterface>()
        for (network in connectivity.allNetworks) {
            val properties = connectivity.getLinkProperties(network) ?: continue
            val capabilities = connectivity.getNetworkCapabilities(network) ?: continue
            if (!capabilities.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_VPN)) continue
            val name = properties.interfaceName ?: continue
            val systemInterface = runCatching { NetworkInterface.getByName(name) }.getOrNull() ?: continue
            result += BoxNetworkInterface().apply {
                this.name = name
                index = systemInterface.index
                mtu = runCatching { systemInterface.mtu }.getOrDefault(1500)
                addresses = StringArray(
                    systemInterface.interfaceAddresses.map {
                        // Inet6Address.hostAddress can include a scope (e.g. %wlan0).
                        // libbox parses these strings as IP prefixes, which cannot
                        // contain an IPv6 zone identifier.
                        val host = it.address.hostAddress.substringBefore('%')
                        "$host/${it.networkPrefixLength}"
                    }.iterator(),
                )
                dnsServer = StringArray(
                    properties.dnsServers.mapNotNull { it.hostAddress }.iterator(),
                )
                flags = OsConstants.IFF_UP or OsConstants.IFF_RUNNING
                type = when {
                    capabilities.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) -> Libbox.InterfaceTypeWIFI
                    capabilities.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR) -> Libbox.InterfaceTypeCellular
                    capabilities.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET) -> Libbox.InterfaceTypeEthernet
                    else -> Libbox.InterfaceTypeOther
                }
                metered = !capabilities.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_METERED)
            }
        }
        return InterfaceArray(result.iterator())
    }

    override fun underNetworkExtension(): Boolean = false
    override fun includeAllNetworks(): Boolean = false
    override fun readWIFIState(): WIFIState? = null
    override fun systemCertificates(): StringIterator = StringArray(emptyList<String>().iterator())
    override fun clearDNSCache() = Unit
    override fun sendNotification(notification: Notification) = Unit

    private fun physicalNetwork(): Network? {
        val preferred = bestNetwork ?: connectivity.activeNetwork
        if (preferred != null && connectivity.getNetworkCapabilities(preferred)?.let {
                it.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET) &&
                it.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_VPN)
            } == true) return preferred
        return connectivity.allNetworks.firstOrNull { network ->
            connectivity.getNetworkCapabilities(network)?.let {
                it.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET) &&
                it.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_VPN) &&
                it.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED)
            } == true
        } ?: connectivity.allNetworks.firstOrNull { network ->
            connectivity.getNetworkCapabilities(network)?.let {
                it.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET) &&
                it.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_VPN)
            } == true
        }
    }

    @Synchronized private fun publishDefaultNetwork(network: Network?) {
        val listener = monitorListener ?: return
        val selected = network ?: physicalNetwork() ?: run {
            if (lastNetworkKey != null) { lastNetworkKey = null; VpnSession.networkChanged() }
            listener.updateDefaultInterface("", -1, false, false)
            vpnService?.refreshUnderlyingNetworks(null)
            return
        }
        val properties = connectivity.getLinkProperties(selected) ?: return
        val name = properties.interfaceName ?: return
        val index = runCatching { NetworkInterface.getByName(name)?.index ?: -1 }.getOrDefault(-1)
        if (index < 0) return
        val capabilities = connectivity.getNetworkCapabilities(selected)
        val key = "$selected|$properties|$capabilities"
        if (key != lastNetworkKey) { lastNetworkKey = key; VpnSession.networkChanged() }
        vpnService?.refreshUnderlyingNetworks(selected)
        listener.updateDefaultInterface(
            name,
            index,
            capabilities?.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_METERED) == false,
            false,
        )
    }

    private class InterfaceArray(
        private val iterator: Iterator<BoxNetworkInterface>,
    ) : NetworkInterfaceIterator {
        override fun hasNext(): Boolean = iterator.hasNext()
        override fun next(): BoxNetworkInterface = iterator.next()
    }

    internal class StringArray(private val iterator: Iterator<String>) : StringIterator {
        override fun len(): Int = 0
        override fun hasNext(): Boolean = iterator.hasNext()
        override fun next(): String = iterator.next()
    }
}
