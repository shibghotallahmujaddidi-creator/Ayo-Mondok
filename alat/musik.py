"""Membuat musik latar Ayo Mondok! (karya asli, tanpa rekaman orang lain).
Dua lapis yang selaras: melodi.mp3 dan rebana.mp3, 16 birama, bisa diulang tanpa jeda.
Pakai: python3 alat/musik.py   (perlu numpy dan ffmpeg)"""
import numpy as np, subprocess, os
SR=44100;B=60/104;S=B/4;L=16*4*B;N=round(L*SR);rng=np.random.default_rng(11)
T=lambda d:np.arange(int(SR*d))/SR
hz=lambda m:440*2**((m-69)/12)
def bp(x,a,b):
    X=np.fft.rfft(x);q=np.fft.rfftfreq(len(x),1/SR)+1e-6;return np.fft.irfft(X/(1+(q/b)**4)/(1+(a/q)**4),len(x))
def put(buf,t,x,g=1,pan=0):   # ekor nada melingkar ke awal supaya sambungannya mulus
    i=(int(t*SR)+np.arange(len(x)))%N
    np.add.at(buf[:,0],i,x*g*np.cos((pan+1)*np.pi/4)*1.414);np.add.at(buf[:,1],i,x*g*np.sin((pan+1)*np.pi/4)*1.414)
def tone(f,d,dec,f2=None,h=(1,)):
    t=T(d);fr=np.full(len(t),float(f)) if f2 is None else f2+(f-f2)*np.exp(-t*18);ph=2*np.pi*np.cumsum(fr)/SR
    return sum(a*np.sin(ph*(k+1)) for k,a in enumerate(h))*np.exp(-t*dec)*np.minimum(1,t*400)*np.minimum(1,(d-t)*60)
def noise(d,a,b,dec):
    t=T(d);return bp(rng.standard_normal(len(t)),a,b)*np.exp(-t*dec)*np.minimum(1,t*300)*3
mar=lambda m,d=1.:tone(hz(m),d,6)+.35*tone(hz(m)*4,d,18)+.12*tone(hz(m)*9.2,d,50)
bas=lambda m,d:tone(hz(m),d,2.2,h=(1,.4,.15))
def pad(ns,d):
    t=T(d);e=np.sin(np.pi*np.clip(t/d,0,1))**.7
    return sum(np.sin(2*np.pi*hz(n)*k*t+p)*a for n in ns for k,a,p in((1.0015,.5,0),(.9985,.5,2),(2.001,.14,1)))*e/len(ns)
def suling(m,d):
    t=T(d+.12);v=1+.006*np.sin(2*np.pi*5.3*t)*np.clip((t-.18)*4,0,1);sl=1-.03*np.exp(-t*30)
    ph=2*np.pi*np.cumsum(hz(m)*v*sl)/SR;e=np.minimum(1,t*16)*np.clip((d+.12-t)*9,0,1)
    return (np.sin(ph)+.22*np.sin(2*ph)+.07*np.sin(3*ph)+.35*bp(rng.standard_normal(len(t)),hz(m)*.8,hz(m)*3)*.35)*e
C,Am,F,G,Dm,Em=(48,[60,64,67,72]),(45,[57,60,64,69]),(41,[57,60,65,69]),(43,[59,62,67,71]),(50,[57,62,65,69]),(52,[59,64,67,71])
ch=[C,Am,F,G,C,Am,F,G, F,G,Em,Am,Dm,G,C,G]
# melodi suling: (birama, ketukan, panjang, nada)
A1=[(0,0,1,76),(0,1,.5,79),(0,1.5,.5,81),(0,2,2,79),(1,0,1,76),(1,1,.5,74),(1,1.5,.5,72),(1,2,2,69),(2,0,.5,69),(2,.5,.5,72),(2,1,1,74),(2,2,1.5,77),(2,3.5,.5,76),(3,0,3,74)]
A2=[(4,0,1,76),(4,1,.5,79),(4,1.5,.5,81),(4,2,2,84),(5,0,1,81),(5,1,.5,79),(5,1.5,.5,76),(5,2,2,76),(6,0,.5,77),(6,.5,.5,76),(6,1,1,74),(6,2,1,72),(6,3,1,74),(7,0,3,74)]
B1=[(8,0,1.5,81),(8,1.5,.5,79),(8,2,1,77),(8,3,1,81),(9,0,1.5,79),(9,1.5,.5,77),(9,2,2,74),(10,0,1.5,79),(10,1.5,.5,76),(10,2,2,71),(11,0,1,72),(11,1,1,76),(11,2,2,81),(12,0,1,77),(12,1,1,76),(12,2,1,74),(12,3,1,77),(13,0,1,79),(13,1,1,77),(13,2,2,74),(14,0,3,72)]
mel=np.zeros((N,2));reb=np.zeros((N,2))
for b,(r,no) in enumerate(ch):
    t0=b*4*B
    put(mel,t0-.05,pad(no[:3],4*B+.25),.10,-.1)
    for s in range(16):put(mel,t0+s*S,mar(no[[0,2,1,3,2,1,3,2][s%8]]),(.075 if s%4 else .1),-.45)
    for s,d in((0,1.4),(6,.8),(10,1.2)):put(mel,t0+s*S,bas(r-12+(7 if s==10 else 0),d*B+.2),.17)
for b,k,d,m in A1+A2+B1:
    put(mel,(b*4+k)*B,suling(m,d*B),.10,.25);put(mel,(b*4+k)*B+3*S,suling(m,d*B),.018,-.5);put(mel,(b*4+k)*B+6*S,suling(m,d*B),.009,.6)
dum=tone(118,.45,10,66);tak=noise(.14,900,3500,45)*.8+tone(420,.14,40)*.3;ka=noise(.08,2500,7000,70)*.6;shk=noise(.06,5000,12000,80)*.35
for b in range(16):
    t0=b*4*B;p='D.tkD.t.D.tkDtkt' if b%8==7 else 'D.tkD.t.D.tkDkt.'
    for s in range(16):
        t=t0+s*S+rng.uniform(-.004,.004);v=rng.uniform(.85,1.05);q=p[s]
        if q=='D':put(reb,t,dum,.42*v)
        if q=='t':put(reb,t,tak,.22*v,-.35)
        if q=='k':put(reb,t,ka,.17*v,.35)
        put(reb,t,shk,.14*v*(1 if s%4==2 else .45),.5)
os.makedirs('web/musik',exist_ok=True)
g=.80/np.abs(mel+reb).max()
print('panjang ulang',N/SR)
for n,x in(('melodi',mel),('rebana',reb)):
    x=np.concatenate([x[-SR//2:],x,x[:SR//2]])*g   # cadangan 0,5 detik di kedua ujung
    subprocess.run(['ffmpeg','-y','-v','error','-f','f32le','-ar',str(SR),'-ac','2','-i','-','-c:a','libmp3lame','-b:a','80k',f'web/musik/{n}.mp3'],input=x.astype(np.float32).tobytes(),check=True)
    y=x[SR//2:SR//2+N];print(n,'rms dB',round(20*np.log10(np.sqrt((y**2).mean())),1),os.path.getsize(f'web/musik/{n}.mp3')//1024,'KB')
j=np.abs(np.diff((mel+reb)[[-1,0],0]))[0]*g;print('loncatan sambungan',round(float(j),4))
