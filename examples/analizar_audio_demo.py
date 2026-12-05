"""Inspect PulseAudio monitor capture: raw signed 16-bit LE, stereo, 48 kHz.

Requires numpy. Pass one or more files with a two-interaction recording. This
checks signal properties, not that sound reached physical speakers.
"""
import sys
from pathlib import Path
import numpy as np
RATE=48000
for name in sys.argv[1:]:
    raw=np.fromfile(Path(name),dtype='<i2')
    if not len(raw) or len(raw)%2:raise ValueError('empty/incomplete stereo PCM')
    pcm=raw.reshape(-1,2).astype(np.float64)/32768.0
    active=np.flatnonzero(np.max(np.abs(pcm),axis=1)>0.001)
    if not len(active):raise ValueError('no signal detected')
    runs=[r for r in np.split(active,np.flatnonzero(np.diff(active)>0.035*RATE)+1) if len(r)>100]
    if len(runs)!=2:raise ValueError(f'expected two tones, got {len(runs)}')
    print(name,'seconds',round(len(pcm)/RATE,3),'peak',round(float(np.max(np.abs(pcm))),5))
    for ix,(run,expected) in enumerate(zip(runs,(660,440))):
        wave=pcm[run[0]:run[-1]+1,0]; dur=len(wave)/RATE
        n=2**int(np.ceil(np.log2(len(wave)))); freq=int(np.argmax(np.abs(np.fft.rfft(wave*np.hanning(len(wave)),n))))*RATE/n
        print('event',ix+1,'seconds',round(dur,4),'frequency_hz',round(freq,1))
        if not (0.10<dur<0.14 and abs(freq-expected)<15):raise ValueError('unexpected recorded sound')
    if np.max(np.abs(pcm))>0.13:raise ValueError('peak exceeds expected level')
