"""Run after cargo build --release, on Linux, with Python 3."""
import os,pty,termios,fcntl,struct,time,subprocess,select,signal
binary=os.environ.get('COUCHFETCH_BIN','target/release/couchfetch')
env=dict(os.environ,TERM='xterm-256color',LANG='C.UTF-8')
env.pop("NO_COLOR",None)
def capture(seconds):
    data=bytearray()
    end=time.monotonic()+seconds
    while time.monotonic()<end and select.select([master],[],[],max(0,end-time.monotonic()))[0]:
        data.extend(os.read(master,65536))
    return bytes(data)
def size(w,h):
    fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack("HHHH",h,w,0,0))
for args in [['--demo'],['--demo','--once'],['--scene','lake']]:
    master,slave=pty.openpty()
    size(80,24)
    orig=termios.tcgetattr(slave)
    p=subprocess.Popen([binary]+args,env=env,stdin=slave,stdout=slave,stderr=slave)
    try:
        buf=capture(.45)
        assert b'couchfetch' in buf and '▀'.encode() in buf,buf[:200]
        assert (b'DEMO' in buf)==('--demo' in args)
        if '--once' not in args:
            assert b'?1049h' in buf
            os.write(master,b' ')
            capture(.22)
            assert len(capture(.2))==0
            os.write(master,b'\t')
            assert len(capture(.16))>300
            size(45,13)
            p.send_signal(signal.SIGWINCH)
            assert b'Resize' in capture(.3)
            size(100,24)
            p.send_signal(signal.SIGWINCH)
            assert b'couchfetch' in capture(.32)
            os.write(master,b' ')
            capture(.13)
            assert len(capture(.3))>300
            os.write(master,b'q')
            assert b'?1049l' in capture(.2)
        assert p.wait(timeout=2)==0
        assert orig==termios.tcgetattr(slave)
        print('passed',args)
    finally:
        if p.poll() is None:
            p.kill()
            p.wait()
        os.close(master)
        os.close(slave)
assert b'\033' not in subprocess.check_output([binary,'--demo'])
assert subprocess.run([binary,'--fps','0'],stderr=subprocess.PIPE).returncode==2
print('passed redirected output and invalid arguments')
