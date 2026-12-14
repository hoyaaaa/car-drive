"""프로젝트 정적 서버 + 렌더 결과 수신(POST /result → RESULT_PATH). 사용: serve.py PORT ROOT RESULT_PATH"""
import sys, http.server, functools
port, root, result = int(sys.argv[1]), sys.argv[2], sys.argv[3]
class H(http.server.SimpleHTTPRequestHandler):
    def do_POST(self):
        n = int(self.headers.get('Content-Length', 0)); body = self.rfile.read(n)
        if self.path == '/result':
            open(result + '.tmp', 'wb').write(body); __import__('os').replace(result + '.tmp', result)
        self.send_response(204); self.end_headers()
    def log_message(self, *a): pass
http.server.ThreadingHTTPServer(('127.0.0.1', port), functools.partial(H, directory=root)).serve_forever()
