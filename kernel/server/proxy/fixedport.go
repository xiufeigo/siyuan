// SiYuan - https://github.com/siyuan-note/siyuan
// Copyright (c) 2020-present, b3log.org
// SPDX-License-Identifier: AGPL-3.0-or-later

package proxy

import (
	"crypto/tls"
	"errors"
	"net"
	"net/http"
	"net/http/httputil"
	"net/url"

	"github.com/siyuan-note/logging"
	"github.com/siyuan-note/siyuan/kernel/util"
	"github.com/soheilhy/cmux"
)

// shouldSkipFixedPortService 表示移动端直接监听应用端口，不启动桌面端浏览器扩展使用的固定端口反代。
func shouldSkipFixedPortService() bool {
	return util.IsMobileContainer()
}

func InitFixedPortService(host string, certPath, keyPath string) {
	if shouldSkipFixedPortService() {
		return
	}
	initFixedPortService(host, certPath, keyPath, util.FixedPort)
}

func initFixedPortService(host, certPath, keyPath, fixedPort string) {
	// 只关闭额外反代；主服务仍可使用自己的端口。移动端在进入这里之前已经返回。
	if !util.FixedPortEnabled {
		return
	}

	if fixedPort != util.ServerPort {
		if util.IsPortOpen(fixedPort) {
			return
		}

		addr := host + ":" + fixedPort

		// 启动一个固定 6806 端口的反向代理服务器，这样浏览器扩展才能直接使用 127.0.0.1:6806，不用配置端口
		proxy := newFixedPortReverseProxy(util.ServerURL)

		if "" != certPath {
			logging.LogInfof("fixed port service [%s] is running (HTTP/HTTPS dual mode)", addr)

			ln, listenErr := net.Listen("tcp", addr)
			if listenErr != nil {
				logging.LogWarnf("boot fixed port service [%s] failed: %s", addr, listenErr)
				return
			}

			// 双栈监听下仍需按开关强制加密，否则明文的 6806 端口会继续放行全部 API 请求
			// https://github.com/siyuan-note/siyuan/security/advisories/GHSA-hpj5-f7cj-vvwr
			handler := util.TLSRedirectHandler(proxy)
			if _, _, serveErr := util.ServeMultiplexed(ln, handler, certPath, keyPath, nil, nil); serveErr != nil {
				if !errors.Is(serveErr, cmux.ErrListenerClosed) && !errors.Is(serveErr, http.ErrServerClosed) {
					logging.LogWarnf("fixed port cmux serve error: %s", serveErr)
				}
			}
		} else {
			logging.LogInfof("fixed port service [%s] is running", addr)
			server := util.NewInboundHTTPServer(proxy)
			server.Addr = addr
			if proxyErr := server.ListenAndServe(); nil != proxyErr {
				logging.LogWarnf("boot fixed port service [%s] failed: %s", util.ServerURL, proxyErr)
			}
		}
		logging.LogInfof("fixed port service [%s] is stopped", addr)
	}
}

func newFixedPortReverseProxy(target *url.URL) *httputil.ReverseProxy {
	return &httputil.ReverseProxy{
		Rewrite: func(request *httputil.ProxyRequest) {
			request.SetURL(target)
			request.Out.Host = request.In.Host
			request.SetXForwarded()
			// 第三方无法得知该进程内标记，内核仅凭它放行内置代理追加的客户端地址。
			request.Out.Header.Set(util.LocalProxyHeader, util.LocalProxyToken)

			// 反代以 HTTPS 回源内核，内核据此会把明文客户端的连接误判为 TLS，
			// 因此显式标记客户端侧的真实连接方式；调用方伪造的同名头部一律清除。
			// 这里必须判断原始请求（request.In）而不是改写后的请求：改写后的请求是 HTTPS 回源。
			request.Out.Header.Set(util.ClientTLSHeader, util.ClientTLSHeaderPlaintextValue)
			if request.In.TLS != nil {
				request.Out.Header.Set(util.ClientTLSHeader, util.ClientTLSHeaderValue)
			}
		},
		Transport: &http.Transport{
			TLSClientConfig: &tls.Config{InsecureSkipVerify: true},
		},
	}
}
