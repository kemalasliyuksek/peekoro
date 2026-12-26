import math, sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import wear
W,H,S,N=52,46,5,24
GY=41; CX=26
BG=(31,31,34); GR=(52,52,57); K=(34,28,40); WH=(250,249,244); RED=(216,72,76)
def M(n,c,l,d,w,g,g2,eye=K,spot=None,cheek=None): return dict(n=n,c=c,l=l,d=d,w=w,g=g,g2=g2,eye=eye,spot=spot,cheek=cheek or g2,m=(198,150,226) if n=="Melanoid" else g)
MORPHS=[
 M("Leucistic",(250,190,200),(255,220,224),(222,146,164),(255,236,232),(204,62,104),(240,120,150)),
 M("Wild type",(112,108,78),(146,142,104),(80,76,56),(164,156,120),(124,58,74),(172,92,104),spot=(78,74,52),cheek=(150,108,84)),
 M("Melanoid",(72,72,92),(104,104,128),(50,50,66),(98,98,120),(92,66,116),(136,104,164),eye=(20,18,26),cheek=(104,80,120)),
 M("Golden albino",(250,208,104),(255,232,158),(220,168,66),(255,240,196),(236,120,96),(255,170,140),eye=(176,52,72)),
 M("Axanthic",(158,164,180),(194,200,212),(118,124,142),(208,212,222),(96,102,126),(136,144,168),spot=(128,134,152),cheek=(184,164,180)),
 M("Copper",(196,138,104),(224,172,138),(156,102,74),(232,194,164),(150,60,60),(200,98,90),eye=(110,36,40),spot=(164,108,78)),
 M("Lavender",(190,172,220),(216,202,240),(150,130,186),(228,218,244),(128,84,160),(176,128,204),spot=(162,142,198)),
 M("GFP (glowing)",(130,232,140),(196,255,190),(76,186,104),(212,255,206),(52,196,150),(120,244,200),eye=(24,60,44)),
]
HEAD=["....lllllll","..llccccccc",".lccccccccc","lcccccccccc","ccccccccccc","ccccccccccc","ccccccccccc","ccccccccccc","ccccccccccc",".cccccccccc","..ccccccccc","....ddddddd"]
BODY=[".....cccccc",".....cccwww","....ccccwww","....cccwwww","....cccwwww","....cccwwww","....ddccccc"]
SPH=[(4,2),(8,1),(17,2),(14,1),(2,6),(19,7),(10,3)]; SPB=[(5,3),(16,4),(5,5)]
# Hand-drawn wave: fingers fan around the arm's direction and trail its motion
WAVE=[
["........l...","......l.c.l.",".......ccc..",".......cccd.","......cccd..","..lccccd....",".cccccd.....",".ccccd......",".ddd........"],  # up
["............",".......l.l..","........cc.l",".......cccc.","......cccc..","..llcccccd..",".ccccccd....",".ccccdd.....",".ddd........"],  # moving down, fingers trail above
["............","............","............","..........l.",".......lcc..","..llllcccccl",".ccccccccc..",".cccccdd..l.",".dddd......."],  # out
["............","............","..........l.",".......ccc..","......ccccl.","..llcccccc..",".ccccccd..l.",".ccccdd.....",".ddd........"],  # moving up, fingers trail below
]
WOOD,WOOD_D=(178,122,78),(126,82,54)
THINK="none"   # "paw": plain mitten on the chin, "none": head tilt and gills only
ST=["idle","waving","thinking","typing","coffee break","peeking","sleeping","done!","error","GPU hot","limit low","wardrobe","needs approval","music","petted","walking","desk work","cooling off","heating up","giggle","surprise","dizzy","look around","gill flick","hot puff","asleep","yawn","doze off","wake up","dream","get ready","sitting"]
Z=8; BREATH=36   # how far the head sinks when asleep, frames per breath
NOD=[0,0,0,0,1,1,2,2,3,0,0,0,0,1,1,2,3,4,4,2,1,1,2,3,4,5,6,7,8,8]      # dozes off: nods, catches itself, gives in
RISE=[8]*9+[7,5,4,2,1,0]+[0]*13
GAPE=[0,0,0,0,1,2,3,4,4,4,4,4,4,3,2,1]+[0]*6
# Heating up plays once, from idle to hot: notice it, turn red, let off steam like a kettle, wilt
WARM=[0,.08,.16,.28,.4,.52,.64,.78,.9,1,1,1,1,1,1,1,1,1]
WILT=[.1,.15,.2,.15,.1,.05,.1,.2,.5,.6,.45,.2,0,-.15,-.3,-.4,-.4,-.35]
# Cooling off plays once, from hot back to idle: shake the sweat off, breathe out, smile
SHAKE=[0,0,1,-2,2,-2,2,-2,2,-2,1,-1]+[0]*12
HEAT=[1,1,.95,.88,.8,.7,.6,.5,.4,.3,.2,.1]+[0]*12
DROPS=((3,-1,1.9,2.6),(3,1,1.5,2.0),(4,1,2.1,2.7),(5,-1,1.4,2.1),(5,-1,2.2,1.7),(6,1,1.8,2.4),(7,-1,1.8,2.7),(7,1,2.3,1.8),(8,1,1.4,2.3),(9,-1,2.0,2.1))   # frame, side, speed out and up
WHEAD=["....llllllll........","..llcccccccccll.....",".lcccccccccccccl....","lcccccccccccccccll..","cccccccccccccccccccl","cccccccccccccccccccc","cccccccccccccccccccc","cccccccccccccccccccc","cccccccccccccccccccd",".cccccccccccccccccd.","..ccccccccccccccdd..","....ddddddddddd....."]
WBODY=["..cccccccc",".cccccccww",".ccccccwww","ccccccwwww","ccccccwwww","ccccccwwww",".dcccccww."]
STRIDE=[3,2,1,0,-1,-2,-3,-2,0,2,3,3]; LIFT=[0,0,0,0,0,0,0,1,2,2,1,0]; DIP=[1,1,0,0,0,0,1,1,0,0,0,0]
RED_HOT,SWEAT=(232,70,66),(130,206,250)   # heat colours the top of the head and the paws
BLUSH=[None]   # the colour in between, see themes.py
def flush(c,t):
    c=tuple(int(a*(1-t)+b*t) for a,b in zip(c,RED_HOT))
    return tuple(int(a+(b-a)*1.7*t*(1-t)) for a,b in zip(c,BLUSH[0])) if BLUSH[0] else c
def walk(q,f,bg,gr,typ=False,hot=False):
    im=Image.new("RGB",(W,H),bg)
    def p(x,y,c):
        x,y=int(round(x)),int(round(y))
        if 0<=x<W and 0<=y<H: im.putpixel((x,y),c)
    def r(x,y,w,h,c):
        for j in range(h):
            for i in range(w): p(x+i,y+j,c)
    mix=lambda a,b,t:tuple(int(u*(1-t)+v*t) for u,v in zip(a,b))
    r(0,GY,W,H-GY,gr); ph=f/N*2*math.pi; t=f%12
    if not typ:
        for g_ in range(0,W+12,12): r(g_-t,GY+2,3,1,mix(gr,(255,255,255),.12))
    hx=18; by=GY-10+DIP[t]; hy=GY-22+DIP[(t-1)%12]
    if typ: hx=12; by=GY-9; hy=GY-21+(1 if (f//6)%2 else 0)
    bx=hx+4
    def gill(sx,sy,sd,a,ln,g,g2):
        nx,ny=sd*math.sin(a),math.cos(a)
        pts=[(sx+sd*i*math.cos(a),sy-i*math.sin(a)-(i/ln)**2*1.2) for i in range(ln)]
        for i in(3,5,7):
            if i<ln:
                x,y=pts[i]
                for u in(1,2): p(x-nx*u,y-ny*u,g2)
                p(x+nx*2,y+ny*2,g2)
        for x,y in pts: p(x,y,g); p(x+nx,y+ny,g)
        p(pts[-1][0]+sd*.6,pts[-1][1]-1,g2)
    fg,fg2=mix(q["g"],q["d"],.35),mix(q["g2"],q["d"],.35); fc=mix(q["c"],q["d"],.7)
    sway=.08*math.sin(ph*2)-(.3 if hot else 0)
    for sx,sy,a,ln in((13,1,1.0,6),(16,3,.6,6),(18,4,.2,5)): gill(hx+sx,hy+sy,1,a+sway,ln,fg,fg2)
    # tail trails behind, tip lagging
    for i in range(14):
        ty=by+3-(i/13)**1.7*4+math.sin(ph*2-i*.22)*(i/13)*1.8; th=4-(i>7)-(i>11)
        r(bx+1-i,ty,1,th,q["c"] if i<12 else q["g"]); p(bx+1-i,ty-1,q["g2"]); p(bx+1-i,ty+th,q["g"] if i>5 else q["d"])
    def leg(hipx,k,col,foot):
        dx,up=(STRIDE[k],LIFT[k]) if not typ else (0,0); y0=by+6; fy=GY-1-up
        for y in range(y0,fy+1):
            u=(y-y0)/max(1,fy-y0); r(hipx+dx*u,y,3,1,col)
        r(hipx+dx,fy,4,1,foot)
    def limb(ax,ay,ex_,ey_,c,l,d):
        n=max(abs(ex_-ax),abs(ey_-ay),1); pts=[(ax+(ex_-ax)*i/n,ay+(ey_-ay)*i/n) for i in range(int(n)+1)]
        for x,y in pts: r(x,y+1,2,2,d)
        for x,y in pts: r(x,y,2,2,c)
        for x,y in pts[1:]: p(x,y,l)
    # arms swing against the leg on the same side
    fa=-STRIDE[(t+6)%12]; na=-STRIDE[t]
    if not typ: limb(bx+8,by+1,bx+8+fa*.9,by+4-abs(fa)*.4,fc,fc,q["d"])
    leg(bx+(8 if typ else 4),(t+6)%12,fc,q["d"])
    r(bx+2,by-1,8,1,q["d"])
    for y,row in enumerate(WBODY):
        for x,k in enumerate(row):
            if k!=".": p(bx+x,by+y,q[k])
    leg(bx+3,t,q["c"],q["d"])
    for y,row in enumerate(WHEAD):
        for x,k in enumerate(row):
            if k==".": continue
            c=q[k]
            if k=="c" and q["spot"] and any(0<=x-a<2 and 0<=y-b<1+(a%2) for a,b in((5,2),(9,1),(12,3),(3,6))): c=q["spot"]
            if hot and y<6: c=flush(c,(.8-.13*y)*.85)
            p(hx+x,hy+y,c)
    wear.collar(p,hx+3,hy+11,12,hx+13,.7); wear.hat(p,hx-1,hy)
    for sy,a,ln in((2,.75,8),(5,.2,8),(8,-.3,7)): gill(hx+2,hy+sy,-1,a+sway,ln,q["g"],q["g2"])
    ed=1 if typ else 0
    if hot: r(hx+9,hy+5,5,1,q["eye"]); r(hx+10,hy+6,3,1,q["eye"]); r(hx+15,hy+5,4,1,q["eye"]); r(hx+16,hy+6,2,1,q["eye"])
    elif f in(17,18): r(hx+10,hy+6,3,1,q["eye"]); r(hx+16,hy+6,2,1,q["eye"])
    else: r(hx+10+ed,hy+4+ed,3,3,q["eye"]); p(hx+10+ed,hy+4+ed,WH); r(hx+16+ed,hy+4+ed,2,3,q["eye"]); p(hx+16+ed,hy+4+ed,WH)
    wear.spectacles_from_the_side(p,hx,hy)
    r(hx+8,hy+8,2,1,q["cheek"]); 
    if hot:
        for a in range(5): p(hx+12+a,hy+8+(a+f//3)%2,q["m"])
        u=t%6; r(hx+7,hy+2+u,1,2,SWEAT)   # one drop runs down the temple, others stay behind
        for d in(0,6):
            u=(t+d)%12
            if u<7: r(hx-1-u*1.6,hy-1+u*u*.42,1 if u>3 else 2,2,SWEAT)
    else: r(hx+13,hy+9,3,1,q["m"]); p(hx+12,hy+8,q["m"]); p(hx+16,hy+8,q["m"])
    if not typ: limb(bx+3,by+1,bx+3+na*.9,by+4-abs(na)*.4,q["c"],q["l"],q["d"])
    else:
        ta,tb=((0,1),(1,0),(0,1),(1,0),(1,1),(1,1))[(f//2)%6]   # short bursts, then a pause
        dk=WOOD_D
        r(27,GY-5,20,1,WOOD); r(27,GY-4,20,1,dk); r(29,GY-3,2,3,dk); r(42,GY-3,2,3,dk)
        da=mix(q["d"],(0,0,0),.12); limb(bx+8,by,34,GY-9+tb,q["d"],q["d"],da)
        r(28,GY-6,11,1,(150,154,166))
        for i in range(12):   # lid seen from the side, screen glow on the inner edge
            x=38+i//2; r(x,GY-6-i,2,1,(150,154,166)); p(x-1,GY-6-i,(150,214,236) if 0<i<11 else (150,154,166))
        limb(bx+6,by+2,29,GY-9+ta,q["c"],q["l"],q["d"])
    return im
def cell(q,st,f,bg=BG,gr=GR,turn=0,tail=1,sit=None):
    # sit: how it sits (pose 31), a dict: down, dx, hb, jump, look, mouth, perk, lean, eyes, left, right (paws), feet, heat, soft (gills sink instead of flipping down), swish (how far the tip of the tail is down)   # turn: how far the face looks to the right, 0 to 2; tail: its length
    if st==15: return walk(q,f,bg,gr)
    if st==16: return walk(q,f,bg,gr,True)   # desk typing, kept for later
    puff=st==24; im=Image.new("RGB",(W,H),bg); clip=[W]
    def p(x,y,c):
        x,y=int(round(x)),int(round(y))
        if 0<=x<clip[0] and 0<=y<H: im.putpixel((x,y),c)
    def r(x,y,w,h,c):
        for j in range(h):
            for i in range(w): p(x+i,y+j,c)
    r(0,GY,W,H-GY,gr)
    ph=f/N*2*math.pi
    hb=1 if math.sin(ph*2)>0.2 else 0; bb=0; jump=0; x0=CX-11; look=(0,0); blink=f in(17,18); mouth="smile"; perk=.12*math.sin(ph*2); lean=0
    if st==0: look=(1,0) if 5<f<13 else (0,0)
    if st==1: mouth="open"; perk+=.25
    if st==2:
        look=(1,-1); mouth="flat"; perk+=.12
        if THINK=="none":
            side=f<12; look=(1,-1) if side else (-1,-1); lean=-1 if side else 1; hb=1 if f%12 in(9,10,11,0,1) else 0; blink=f in(0,12)
    if st==3: look=((-1,1),(1,1))[(f//4)%2]; hb=(f//3)%2; mouth="flat"
    if st==4: blink=8<=f<=16; perk+=.1; mouth="smile"
    if st==5:
        o=[17,17,14,11,10,10,10,10,10,10,10,10,7,4,3,3,3,3,3,3,6,10,15,17][f]; x0+=o; clip[0]=38; look=(-1,0); lean=2 if 3<f<21 else 0; perk+=.35 if 13<f<20 else 0; blink=f==7
    if st==6: hb=1 if math.sin(ph)>0 else 0; blink=True; mouth="flat"; perk=-.95+.06*math.sin(ph)
    if st==7: jump=[0,1,4,6,6,4,1,0][f%8]; hb=0; mouth="open"; perk=.55 if jump>1 else .1; blink=False
    if st==8: perk=-1.25+.04*math.sin(ph*3); mouth="sad"; hb=1; look=(0,1)
    if st==9: hb=(f//2)%2; mouth="wavy"; perk=-.35+.25*math.sin(ph*4)
    if st==12: look=(0,-1) if f%12<9 else (1,-1); perk+=.2; mouth="open" if f%12 in(3,4,5) else "smile"
    if st==13: hb=1 if f%6<3 else 0; lean=1 if f%12<6 else -1; blink=True; perk+=.15 if f%6<3 else -.15
    if st==14: hb=1 if f%8<4 else 0; blink=False; perk+=.3+.15*math.sin(ph*4)
    if st==15: hb=(f//3)%2; look=(1,0); lean=-1; perk-=.1
    if st==10: look=(1,1); mouth="flat"; perk=-.25+.1*math.sin(ph*2)
    if st==17:
        lean=SHAKE[f]; hb=1 if f<3 or 13<=f<=17 else 0; look=(0,0); blink=12<=f<=18; perk=-.35 if f<3 else -.1 if f<12 else -.5+.1*(f-12) if f<19 else .12
        mouth="wavy" if f<12 else "breath" if f<18 else "smile"
    if st==24: f=6+f; st=18   # lets off steam again, already red
    if st==19: lean=(1,-1)[f%2] if f<12 else 0; hb=f%2 if f<12 else 0; mouth="open" if f<12 else "smile"; perk=.25+.12*(-1)**f if f<12 else .1; blink=False
    if st==20: jump=(2,3,2,0)[f] if f<4 else 0; hb=1 if f==4 else 0; mouth="breath" if f<9 else "smile"; perk=.6 if f<8 else .6-.12*(f-7); blink=f in(9,10)
    if st==21:
        lean=round(2*math.sin(f*2*math.pi/10)) if f<25 else 0; hb=1 if f%10<5 else 0; mouth="wavy" if f<25 else "smile"; perk=-.3 if f<25 else 0; blink=f in(25,26)
    if st==22:
        side=-1 if 2<=f<10 else 1 if 12<=f<20 else 0; look=(side,0); lean=-side; blink=f in(10,11,20); hb=1 if side and f%8<4 else 0; perk=.15 if side else 0
    if st==23: perk=(0,.35,.6,.2,-.3,-.1,.45,.6,.2,-.25,-.1,0)[f]; blink=f in(4,5); hb=1 if f in(4,5,9) else 0
    if st==18:
        look=(0,-1) if f<5 else (0,0); perk=WILT[f]; jump=(0,1,2,1)[f-7] if 7<=f<=10 else 0; hb=1 if f==6 or f in(12,13,15) else 0
        mouth="smile" if f<2 else "flat" if f<7 else "breath" if f<11 else "wavy"; blink=f==5
    sink=0; half=False
    if st in(25,29):
        s_=f/BREATH*2*math.pi; sink=Z; hb=1 if math.sin(s_)>0 else 0; blink=True; mouth="flat" if st==25 else "smile"; perk=-.8+.07*math.sin(s_)
    if st==26:
        g_=GAPE[f]; hb=-1 if g_>2 else 0; blink=f in(2,3,16,17,20); half=f in(1,4,15,18); mouth="gape" if g_ else "flat" if f<18 else "smile"; perk=.13*g_-(.15 if f<4 or 15<f<19 else 0)
    if st==27:
        sink=NOD[f]; hb=0; half=sink<2 and f not in(9,10); blink=sink>1; mouth="flat"; perk=-.1*sink-.05
    if st==28:
        sink=RISE[f]; hb=0; blink=f<6 or f in(17,18,23); half=6<=f<17; mouth="flat" if f<23 else "smile"; perk=-.8+.8*(1-sink/Z)-(.15 if f<20 else 0); lean=(1,-1,1,-1)[f-19] if 19<=f<23 else 0
    if st==30: hb=1; perk=.12+.1*f   # the arms start to lift
    down=0; eyes="open"
    if st==31:
        g=dict(down=3,dx=0,hb=0,jump=0,look=(0,0),mouth="smile",perk=0,lean=0,eyes="open",left=None,right=None,feet=(0,0),heat=0,soft=False,swish=0); g.update(sit)
        down,hb,jump,look,mouth,perk,lean,eyes=(g[k] for k in("down","hb","jump","look","mouth","perk","lean","eyes")); x0+=g["dx"]; blink=eyes=="shut"; half=eyes=="half"
    if st>18: ph=0 if st not in(21,25,29) else ph if st==21 else f/BREATH*2*math.pi
    top=GY-21-jump+down; hy=top+hb+sink; by=top+12; hx=x0-lean; cx=hx+11; bx=x0
    lie=max(0,min(1,(sink-2)/(Z-2)))   # how much of it lies down: tail on the floor, gills loose, paws under the chin
    # tail: tapering, with a fin edge
    wag=math.sin(ph*(4 if st in(1,7) else 1))
    for i in range(12) if lie==0 else (n/2 for n in range(23)):
        tx=bx+5-i*tail; ty=by+4-(i/11)**1.6*(5 if st not in(6,8) else -1)+wag*(i/11)*1.3; t=4-(i>6)-(i>9)
        if st==31: ty+=g["swish"]*(i/11)**1.5
        tx-=.4*i*lie; t-=lie>.6; ty+=(GY-t-(i>10)-ty)*lie
        r(tx,ty,1,t,q["c"] if i<10 else q["g"]); p(tx,ty-1,q["g2"]); p(tx,ty+t,q["g"] if i>4 else q["d"])
    # gills: three plumes per side, the mood dial
    for sd in(-1,1):
        for j,(oy,a0,ln) in enumerate(((2,.62,8),(5,.12,8),(8,-.35,7))):
            if (st in(1,12) and sd>0) or st==7: oy,a0,ln=((0,.8,8),(2,.26,9),(5,-.2,9))[j]   # fan sits just above the hand
            if st==2 and THINK=='none': perk_=perk; perk=perk_+(.3 if (sd>0)==(f<12) else -.25)
            if st==17: a0=a0+sd*lean*.22   # gills whip after the head
            a=a0+perk*(1.15-.2*j)+.07*math.sin(ph*2+j*1.1)
            a+=((.55,.2,-.05)[j]+.05*math.sin(ph)-a)*lie; oy+=((1,4,7)[j]-oy)*lie; ln-=lie>.6 and j==2
            sx=hx+(1 if sd<0 else 20); sy=hy+oy
            if st==2 and THINK=='none': perk=perk_
            nx,ny=sd*math.sin(a),math.cos(a); pts=[]; curl=1.5 if perk>-.5 else -2.5
            if st==31 and g["soft"]: curl=1.5-4*max(0,min(1,(-.3-perk)/.4))
            for i in range(ln):
                pts.append((sx+sd*i*math.cos(a),sy-i*math.sin(a)-(i/ln)**2*(curl*(1-lie)-2*lie)))
            for i in (3,5,7):
                if i<ln:
                    gx,gy=pts[i]
                    for u in(1,2) if lie<.5 else(): p(gx-nx*u+sd*.5*u*math.cos(a),gy-ny*u,q["g2"])
                    p(gx+nx*2,gy+ny*2,q["g2"])
            for gx,gy in pts: p(gx,gy,q["g"]); p(gx+nx,gy+ny,q["g"])
            gx,gy=pts[-1]
            p(gx+sd*.6,gy-1,q["g2"])
    def arm(a,b):
        # one tapering limb: 3px at the shoulder, 2px at a rounded tip, no separate paw
        n=max(abs(a[0]-b[0]),abs(a[1]-b[1]),1); pts=[(round(a[0]+(b[0]-a[0])*i/n),round(a[1]+(b[1]-a[1])*i/n)) for i in range(n+1)]
        for i,(x,y) in enumerate(pts): r(x,y+1,2,3 if i<=n//2 else 2,q["d"])
        for i,(x,y) in enumerate(pts): r(x,y,2,3 if i<=n//2 else 2,q["c"])
        for x,y in pts[1:]: p(x,y,q["l"]); p(x+1,y,q["l"])
    def grip(x,y,left=False):
        for j,row in enumerate((".ll.","lllc","lllc",".dd.")):
            for i,k in enumerate(row[::-1] if left else row):
                if k!=".": p(x+i,y+j,q["c" if left and k=="c" else k])
    sL=(bx+4,by+1); sR=(bx+16,by+1); hL=(bx+2,by+4); hR=(bx+17,by+4)
    if st==15: hL=(hL[0]+(1 if (f//3)%2 else -1),hL[1]); hR=(hR[0]+(1 if (f//3)%2 else -1),hR[1])
    if st in(0,1,2,6,8,9,11,12,13,14,15,17,18,19,20,21,22,23,26,27,28,30): sL,sR,hL,hR=[(x,y+hb) for x,y in(sL,sR,hL,hR)]   # arms breathe with the head
    if st==1: hR=(bx+(25 if (f//3)%2 else 22),by-(0 if (f//3)%2 else 2))
    if st==31:
        sL,sR,hL,hR=[(x,y+hb) for x,y in(sL,sR,hL,hR)]
        if g["left"]: hL=(bx+g["left"][0],by+g["left"][1])
        if g["right"]: hR=(bx+g["right"][0],by+g["right"][1])
    if st==30: hL=(bx+1-f,by+4-f); hR=(bx+18+f,by+4-2*f)
    if st==4: hR=(cx+2,hy+9) if 8<=f<=16 else (cx+6,by+3)
    if st==7: hL=(bx-2,by-1); hR=(bx+21,by-1)
    if st==10: hL=(cx-9,by+2); hR=(cx+6,by+2)
    # feet + body + head
    for n_,fx in enumerate((4,15)):
        up=1 if st==15 and (f//3)%2==n_ else 0
        if not down: r(bx+fx+up,GY-2-jump-up,3,2,q["d"])
    if st==15:   # ground slides by
        for g_ in range(0,W+12,12): r(g_-(f%12),GY+2,3,1,(74,74,80))
    def blit(m,X,Y,sp):
        for y,h in enumerate(m):
            for x,k in enumerate(h+h[::-1]):
                if k==".": continue
                c=q[k]
                if k=="c" and x>=19: c=tuple((a+b)//2 for a,b in zip(q["c"],q["d"]))
                if k=="c" and q["spot"] and any(0<=x-a<2 and 0<=y-b<1+(a%2) for a,b in sp): c=q["spot"]
                if st in(9,17,18) and m is HEAD and y<6: t=(.8-.13*y)*(.85+.15*math.sin(ph*2) if st==9 else .85*(1 if puff else (HEAT if st==17 else WARM)[f])); c=flush(c,t)
                if st==31 and g["heat"] and m is HEAD and y<6: c=flush(c,(.8-.13*y)*g["heat"])
                p(X+x,Y+y,c)
    if sink>2: wear.on_the_floor(p,hx+22,GY,lie)
    blit(BODY,bx,by,SPB); blit(HEAD,hx,hy,SPH)
    wear.collar(p,hx+3,hy+11,16,hx+10+2*turn); wear.hat(p,hx,hy)
    flop=sink>2   # lies on its belly, paws tucked under the chin
    if flop:
        r(cx-10,GY-3,20,3,q["d"]) if lie>.6 else r(cx-8,GY-2,16,2,q["d"])
        for x in(cx-7,cx+1): r(x+1,GY-3,4,1,q["l"]); r(x,GY-2,6,1,q["l"]); r(x,GY-1,6,1,q["c"])
    if st not in(3,7,10) and not flop: arm(sL,hL)
    if not flop and st not in(1,2,3,4,5,7,10,12) or (st==2 and THINK=='none'): arm(sR,hR)
    if down:   # sits: what is below the floor is not there, the feet point at us
        r(0,GY,W,H-GY,gr)
        for x,u in zip((cx-9+lean,cx+3+lean),g["feet"]):
            y=GY-4-u-jump; k=min(down,3)
            r(x+1,y+4-k,4,1,q["l"]); r(x,y+5-k,6,k-1,q["c"]); r(x+1,y+4,4,1,q["d"])
            if k==3: r(x+2,y+2,2,1,q["cheek"])
    # face
    ey=hy+4
    for e in(cx-8+(0,3,5)[turn],cx+5+(0,1,1)[turn]):
        if st in(7,14) or (st==19 and f<12) or eyes=="happy": p(e-1+0,ey+2,q["eye"]);p(e,ey+1,q["eye"]);p(e+1,ey+0,q["eye"]);p(e+2,ey+1,q["eye"]);p(e+3,ey+2,q["eye"])
        elif (st==17 and 3<=f<=11) or (st==18 and 6<=f<=10) or eyes=="squeezed":   # squeezed shut
            s=1 if e<cx else -1; o=e if e<cx else e+2
            p(o,ey,q["eye"]); p(o+s,ey+1,q["eye"]); p(o+2*s,ey+1,q["eye"]); p(o,ey+2,q["eye"])
        elif (st==20 and f<9) or eyes=="wide": r(e-(1 if e<cx else 0),ey-1,4,4,q["eye"]); r(e-(1 if e<cx else 0),ey-1,2,2,WH)   # wide eyes
        elif st==21 and f<25:   # spinning eyes
            for a,b in(((0,0),(1,1),(2,2),(2,0),(0,2)),((1,0),(1,1),(1,2),(0,1),(2,1)))[f//2%2]: p(e+a,ey+b,q["eye"])
        elif st==26 and GAPE[f]>1:   # squeezed by the yawn
            for a in range(3): p(e+a,ey+2-(a==1),q["eye"])
        elif st==28 and 6<=f<10 and e>cx: r(e,ey+2,3,1,q["eye"])   # one eye first
        elif eyes=="one" and e<cx: r(e,ey+2,3,1,q["eye"])
        elif blink: r(e,ey+2,3,1,q["eye"])
        else:
            r(e+look[0],ey+look[1],3,3,q["eye"]); p(e+look[0],ey+look[1],WH)
            if st==8:
                r(e,ey+1,3,1,q["c"]); p(e,ey+2,WH)
                for a in range(4): p(e-(1 if e<cx else 0)+a,ey-1+((3-a)//2 if e<cx else a//2),q["eye"])
            if st==9 or (st==17 and f<3) or (st==18 and f>10) or half: r(e,ey,3,1,q["c"]); r(e-1,ey+1,5,1,q["eye"])
    wear.spectacles(p,cx-7+(0,3,5)[turn],cx+6+(0,1,1)[turn],ey+1,((cx-11,cx-10+(0,3,5)[turn]),(cx+10+turn//2,cx+11)))
    r(cx-10+2*turn,hy+8,2,1,q["cheek"]); r(cx+8+turn//2,hy+8,2,1,q["cheek"]); cx+=2*turn
    my=hy+7; mc=q["m"]
    if mouth=="smile": r(cx-2,my+1,4,1,mc); p(cx-3,my,mc); p(cx+2,my,mc)
    if mouth=="open": r(cx-3,my,6,1,mc); r(cx-2,my+1,4,1,mc); r(cx-1,my+2,2,1,mc)
    if mouth=="flat": r(cx-1,my+1,3,1,mc)
    if mouth=="wavy":
        for a in range(7): p(cx-4+a,my+1+(a+f//3)%2,mc)
    if mouth=="gape":
        g_=GAPE[f]; wd=(3,4,6,6)[g_-1]; r(cx-wd//2,my,wd,g_,mc); r(cx-wd//2+1,my+g_,wd-2,1,mc)
        if g_>2: r(cx-1,my+g_-1,2,1,q["g2"])
    if mouth=="breath": r(cx-1,my,2,2,mc)
    if mouth=="sad": r(cx-2,my+1,4,1,mc); p(cx-3,my+2,mc); p(cx+2,my+2,mc)
    cx-=2*turn
    # props
    if st==25: nap=(cx-7,cx+6,ey+1)
    def raised(fr,left=False):
        px=[(bx+6-x if left else bx+15+x,by-5+y,k) for y,row in enumerate(WAVE[fr]) for x,k in enumerate(row) if k!="."]
        for X0,Y0,_ in px:   # 1px gap so the hand stays readable over the gills
            for a,b in((1,0),(-1,0),(0,1),(0,-1)):
                X,Y=X0+a,Y0+b
                if (X<hx or X>hx+21) and hy+6<Y<GY and 0<=X<W and im.getpixel((X,Y)) in(q["g"],q["g2"]): p(X,Y,bg)
        for X,Y,k in px: p(X,Y,q[k])
    if st==1: raised((f//2)%4)
    if st==12: raised(1 if f%12 in(9,10) else 0)
    if st==7:
        fr=(2,3,0,0,0,1,1,2)[f%8]; raised(fr,True); raised(fr)   # fingers trail the jump
    if st==2:
        up=["..........","....lll...","...lllll..","....lllcd.","....dcccd.","....dcccd.",".....dddd."]
        CHIN=[] if THINK=="none" else up; oy=by-3+hb   # arm, paw and head move as one
        sh=tuple(int(a*.35+b*.65) for a,b in zip(q["c"],q["d"])); paw={(x,y) for y,row in enumerate(CHIN) for x,k in enumerate(row) if k!="."}
        for x,y in paw:   # soft shadow cast on the face
            if y<=3:
                for a,b in((1,0),(-1,0),(0,-1)):
                    if (x+a,y+b) not in paw and hy<=oy+y+b<by+hb and im.getpixel((bx+10+x+a,oy+y+b))!=q['m']: p(bx+10+x+a,oy+y+b,sh)
        for y,row in enumerate(CHIN):
            for x,k in enumerate(row):
                if k!=".": p(bx+10+x,oy+y,q[k])
        n=(f//6)
        r(37,3,13,6,WH)
        for a,b in((37,3),(49,3),(37,8),(49,8)): p(a,b,bg)
        r(38,10,2,2,WH); p(37,13,WH)
        for i in range(n): r(39+i*4,5,2,2,K)
    if st==3:
        tl,tr=(f//2)%2,(f//2+1)%2
        r(cx-14,GY-2,28,1,WOOD); r(cx-14,GY-1,28,1,WOOD_D)
        r(cx-9,GY-9,18,7,(150,154,166)); r(cx-9,GY-9,18,1,(204,208,218)); r(cx-9,GY-3,18,1,(108,112,124)); r(cx-1,GY-7,2,2,WH)
        # arms and paws stay in front of the laptop
        arm((bx+1,by+1),(bx-1,by+3+tl)); arm((bx+19,by+1),(bx+21,by+3+tr))
        grip(bx-1,GY-6+tl,True); grip(bx+19,GY-6+tr)
    if st==4:
        sip=8<=f<=16; X,Y=(cx-3,hy+8) if sip else (cx-5,by+2)
        m1,m2,m3=(58,132,158),(104,184,206),(40,100,124)
        r(X,Y,6,6,m1); r(X+1,Y,2,6,m2); r(X,Y+5,6,1,m3); r(X+1,Y,4,1,(116,74,52))
        arm((bx+16,by+2),(X+10,Y+2))
        r(X+6,Y+1,2,3,q["d"])   # hole of the handle
        r(X+6,Y,3,1,m1); r(X+8,Y,1,5,m1); r(X+6,Y+4,3,1,m3)
        r(X+9,Y+4,3,2,q["c"])   # clears the arm's underside shadow below the handle
        for k,row in enumerate(("ll.","lll","ll.")):   # plain paw around the outer side
            for a,c in enumerate(row):
                if c!=".": p(X+8+a,Y+1+k,q[c])
        if not 8<=f<=16: p(X+2+(f//3)%2,Y-1,(235,235,240)); p(X+4-(f//3)%2,Y-2,(225,225,232))
    if st==5:
        on=3<=f<=21
        if on: arm((min(bx+16,37),by+1),(37,by+2))
        clip[0]=W; r(38,0,W-38,H,(68,68,75)); r(38,0,1,H,(100,100,108))
        if on:
            for k,row in enumerate((".ll.","llll","llll","lllc",".cc.","....")):
                for a,c in enumerate(row):
                    if c!=".": p(37+a,by+k,(48,48,54) if c=="s" else q[c])
    if st==6:
        for i in range(3):
            t=(f+i*8)%24; zx,zy=38+t//4,16-t//2; c=(150,160,210)
            z=3 if t<12 else 4
            r(zx,zy,z,1,c); r(zx,zy+z-1,z,1,c)
            for a in range(z): p(zx+z-1-a,zy+a,c)
    if st==7:
        for i,(a,b) in enumerate(((5,8),(46,10),(10,20),(43,24),(26,4))):
            if (f//3+i)%3: c=(255,222,110); p(a,b,c); p(a-1,b,c);p(a+1,b,c);p(a,b-1,c);p(a,b+1,c)
    if st==8:
        r(cx-2,hy-9,5,5,RED); r(cx-1,hy-10,3,7,RED); r(cx,hy-9,1,3,WH); p(cx,hy-5,WH)
        if f%12<9: r(cx+9,hy+5+(f%12)//3,1,2,(130,206,250))
    if st==9:
        for i,d in enumerate((0,8,16)):
            u=(f+d)%24
            if u<14: r(cx-6+i*6+(u//3)%2,hy-2-u//2,1,2,(196,196,204))
        for a,d in((hx+3,0),(hx+18,6)):
            u=(f+d)%12
            if u<8: r(a,hy+2+u//2,1,2,(130,206,250))
    if st==26 and 8<=f<16: p(cx-9,hy+6+(f-8)//3,SWEAT); p(cx-9,hy+7+(f-8)//3,SWEAT)   # a tear
    if st==25:
        for i in range(2):   # Z, growing as it rises
            t=(f+i*18)%36
            if t<30:
                zx,zy=39+t//6+(t//9)%2,18-t//2; z=3 if t<14 else 4; c=(150,160,210)
                r(zx,zy,z,1,c); r(zx,zy+z-1,z,1,c)
                for a in range(z): p(zx+z-1-a,zy+a,c)
        b=(math.sin(s_-.9)+1)/2; R=round(1+2.2*b); X,Y=cx+4+R//2,hy+8   # bubble on the nose
        for y in range(-R,R+1):
            for x in range(-R,R+1):
                d=x*x+y*y
                if d<=R*R+.5: p(X+x,Y+y,(214,238,250) if d>(R-1)**2 else tuple((a+3*v)//4 for a,v in zip(im.getpixel((X+x,Y+y)),(214,238,250))))
        if R>1: p(X-1,Y-1,WH)
        wear.spectacles(p,*nap)   # the bubble grows behind the glasses
    if st==29:
        u=min(f,35-f); wh=(246,246,250)
        if u>1: r(cx-10,hy-4,2,2,wh)
        if u>2: r(cx-13,hy-8,3,3,wh)
        if u>4:   # a fish swims through the dream
            r(2,2,19,11,wh); r(1,4,21,7,wh); r(4,1,15,13,wh)
            x=5+(f-5)//4; y=6+(f//5)%2; a=(240,140,84); r(x+2,y,5,3,a); p(x+7,y+1,a); r(x,y-1+(f//2)%2,1,2,a); r(x,y+2-(f//2)%2,1,2,a); p(x+1,y+1,a); p(x+6,y,K)
    if st==20 and f<8:
        am=(255,214,110)
        if wear.worn("head"): r(cx-1,hy-13,4,9,wear.FRAME)   # or it is lost on a hat
        r(cx,hy-12,2,5,am); r(cx,hy-6,2,2,am)
    if st==21 and f<25:
        for i in range(3):   # stars circle the head, dimmer behind it
            a=f*.42+i*2.094; x,y=cx+12*math.cos(a),hy-4+2.4*math.sin(a); c=(255,222,110) if math.sin(a)>0 else (176,150,84)
            p(x,y,c); p(x-1,y,c); p(x+1,y,c); p(x,y-1,c); p(x,y+1,c)
    if st==18:
        for dx,sd,d in((-5,-1,0),(0,0,0),(5,1,0),(-3,-.6,2),(3,.6,2)):   # one burst of steam, fanning out
            u=f-8-d
            if 0<=u<6:
                z=(2,4,4,3,2,1)[u]; X,Y,c=round(cx+dx+sd*u*1.4-z/2),round(GY-24-u*2.6-(2 if sd==0 else 0)),(214,214,222) if u<3 else (170,170,180)
                if z>2: r(X+1,Y,z-2,z,c); r(X,Y+1,z,z-2,c)   # round puff
                else: r(X,Y,z,z,c)
        for a,d in((hx+3,12),(hx+18,14)):
            if f>=d: r(a,hy+2+(f-d)//2,1,2,(130,206,250))
    if st==17:
        for a in((hx+3),(hx+18)):
            if f<3: r(a,hy+2+f,1,2,(130,206,250))
        for f0,sd,vx,vy in DROPS:
            u=f-f0+1
            if 1<=u<=8:
                x,y=cx+sd*(7+vx*u),hy-2-vy*u+.42*u*u
                if y<GY-1: r(x,y,2 if u<3 else 1,2,(130,206,250))
    if st==10:
        v=4-f//6; c=[RED,(240,150,70),(240,206,90),(110,200,120)][v-1]
        arm((bx+3,by+1),(bx+1,by+3)); arm((bx+17,by+1),(bx+19,by+3))
        r(cx-8,by+2,16,6,(40,40,48)); r(cx-7,by+3,14,4,(84,84,96)); r(cx+8,by+4,1,2,(40,40,48))
        for i in range(v): r(cx-6+i*3,by+4,2,2,c)
        grip(bx,by+3,True); grip(bx+18,by+3)
    if st in(11,13):
        k=f//6 if st==11 else 3; ty=hy
        if k==0: r(cx-8,ty,16,1,(70,60,80)); r(cx-5,ty-7,10,7,(92,78,104)); r(cx-5,ty-2,10,2,(232,180,80)); r(cx-3,by,2,3,RED); r(cx+1,by,2,3,RED); r(cx-1,by+1,2,1,(150,40,50))
        if k==1: r(cx-7,ty-3,14,3,RED); r(cx-5,ty-5,10,2,RED); r(cx-8,ty,16,2,WH); r(cx-2,ty-7,4,2,WH); r(cx-7,by,14,2,RED); r(cx+2,by+2,3,4,(170,48,56))
        if k==2:
            g=(250,206,80); r(cx-6,ty-2,12,3,g)
            for a in(-6,-1,0,5): r(cx+a,ty-5,1,3,g)
            p(cx-4,ty-1,RED); p(cx+3,ty-1,RED); r(cx-9,ey,6,3,K); r(cx+3,ey,6,3,K); r(cx-3,ey,6,1,K); p(cx-8,ey,WH); p(cx+4,ey,WH)
        if k==3:
            h=(70,74,92); r(cx-8,ty-2,16,2,h); r(cx-10,ty-1,3,2,h); r(cx+7,ty-1,3,2,h); r(cx-11,ty+1,2,3,h); r(cx+9,ty+1,2,3,h); r(cx-12,ey-1,3,5,(92,196,220)); r(cx+9,ey-1,3,5,(92,196,220))
    if st==12:
        am=(246,190,84); r(38,1,11,12,am)
        for a,b in((38,1),(48,1),(38,12),(48,12)): p(a,b,bg)
        r(39,13,2,1,am); p(39,14,am)
        r(41,3,5,1,K); r(45,4,2,3,K); r(43,7,2,2,K); r(43,10,2,1,K); p(41,4,K)
    if st==13:
        for i,(a,d) in enumerate(((5,0),(44,8),(40,16))):
            t=(f+d)%24; y=16-t//2; c=((255,214,110),(150,214,236),(240,150,190))[i]; xx=a+(1 if (t//4)%2 else 0)
            if t<20 and y>4: r(xx,y,2,2,c); r(xx+1,y-4,1,5,c); r(xx+2,y-4,2,1,c); p(xx+3,y-3,c)
    if st==14:
        for i,(a,d) in enumerate(((6,4),(43,0),(24,14))):
            t=(f+d)%24; y=15-t//2 if i<2 else 13-t//2; c=(240,86,120)
            if t<20 and y>=1: p(a,y,c);p(a+1,y,c);p(a+3,y,c);p(a+4,y,c);r(a,y+1,5,1,c);r(a+1,y+2,3,1,c);p(a+2,y+3,c)
    return im
def font(z): return ImageFont.truetype(sys.argv[1],z)
def grid(cells,cols,bg=(20,20,22)):
    F=font(15)
    cw,ch=W*S+8,H*S+30; rows=-(-len(cells)//cols)
    im=Image.new("RGB",(cols*cw+8,rows*ch+4),bg); d=ImageDraw.Draw(im)
    for i,(t,c) in enumerate(cells):
        x,y=8+i%cols*cw,6+i//cols*ch; im.paste(c.resize((W*S,H*S),0),(x,y)); d.text((x+2,y+H*S+3),t,font=F,fill=(205,205,212))
    return im
def save(frames,name):
    frames[0].save(OUT/name,save_all=True,append_images=frames[1:],duration=110,loop=0)
if __name__=="__main__":
    OUT=Path(__file__).parent/"gifs"; OUT.mkdir(exist_ok=True)
    save([grid([(ST[s],cell(MORPHS[0],s,f)) for s in range(16)],4) for f in range(N)],"poses.gif")
    save([grid([(m["n"],cell(m,i%2,(f+i*3)%N)) for i,m in enumerate(MORPHS)],4) for f in range(N)],"morphs.gif")
    save([cell(MORPHS[0],16,f).resize((W*8,H*8),0) for f in range(N)],"desk-work.gif")
