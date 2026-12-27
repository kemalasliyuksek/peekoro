# Screen-edge peek: only what fits inside the screen is drawn, the edge clips the rest.
import math, sys
from PIL import Image
from pathlib import Path
from poses import *
EW,EH,E,Z=62,62,52,10
FR=46
OUT=[0]*9+[.18,.45,.75,.98,1.1,1.04]+[1]*21+[1.04,.8,.45,.12]+[0]*6
PAW=[".llll","lllll","llllc",".cccc"]
CUR=["k.....","kk....","kwk...","kwwk..","kwwwk.","kwwwwk","kwwkkk","kk.kwk","....kk"]
def ease(t): t=max(0,min(1,t)); return t*t*(3-2*t)
def edge(q,f,bg=BG,scene=True,e=None,hot=False,heat=None,shake=0,shut=False,gaze=(0,0),mouth=None,paws=True,tail=True):
    # e: how far out it is, 0 to 1; hot: the face; heat: the colour, 0 to 1; shake: head to the side, eyes shut; paws: whether they hold on to the edge; tail: whether it shows
    im=Image.new("RGB",(EW,EH),bg)
    def p(x,y,c,lim=E):
        x,y=int(round(x)),int(round(y))
        if 0<=x<lim and 0<=y<EH: im.putpixel((x,y),c)
    heat=(1 if hot else 0) if heat is None else heat
    e=OUT[f] if e is None else e; idle=15<=f<36
    nod=1 if idle and (f//5)%2 else 0
    if e>0:
        th=math.radians(24 if not 23<=f<32 else 18)
        cx,cy=E-10+(1-e)*30+shake,33+nod; th+=shake*.05
        # tail arches over the head from behind: thick, finned, round tip, one shade darker
        tc=tuple((3*a+2*b)//5 for a,b in zip(q["c"],q["d"])); L=48; off=(1-min(e,1))*28
        pts=[]
        for i in range(L):
            # root stays behind the edge; only the tail shows, curling up; the wave travels to the tip
            u=i/(L-1); a=math.radians(160+14*math.sin(math.pi*min(1,u*1.3))-95*u**1.7+16*u*math.sin(f*.36-u*3))
            x,y=(E+4+off,21+nod) if not pts else (pts[-1][0]+.5*math.cos(a),pts[-1][1]-.5*math.sin(a))
            pts.append((x,y,3.3*(1-u**1.5)**.9+.4))
        def disc(extra,dy,c):
            for x,y,w in pts:
                w+=extra
                for yy in range(int(y-w)-1,int(y+w)+2):
                    for xx in range(int(x-w)-1,int(x+w)+2):
                        if (xx-x)**2+(yy-y-dy)**2<=w*w: p(xx,yy,c)
        if tail: disc(.5,.6,q["g"]); disc(.6,-.7,q["g2"]); disc(0,0,tc)
        def rot(ox,oy,t,u,v): return ox+u*math.cos(t)+v*math.sin(t), oy-u*math.sin(t)+v*math.cos(t)
        def sprite(m,ox,oy,t,sp):   # inverse mapping, so a tilted sprite never gets holes
            hh=len(m)/2
            for y in range(EH):
                for x in range(E):
                    u=(x-ox)*math.cos(t)-(y-oy)*math.sin(t); v=(x-ox)*math.sin(t)+(y-oy)*math.cos(t)
                    i,j=math.floor(u+11),math.floor(v+hh)
                    if not(0<=i<22 and 0<=j<len(m)): continue
                    k=(m[j]+m[j][::-1])[i]
                    if k==".": continue
                    c=q[k]
                    if k=="c" and i>=19: c=tuple((a+b)//2 for a,b in zip(q["c"],q["d"]))
                    if k=="c" and q["spot"] and any(0<=i-a<2 and 0<=j-b<1+(a%2) for a,b in sp): c=q["spot"]
                    if heat and m is HEAD and j<6: c=flush(c,(.8-.13*j)*.85*heat)
                    p(x,y,c)
        # body: straight-sided and short; its right side always runs past the edge, so it can't detach
        by_=cy-nod; bl=tuple((a+b)//2 for a,b in zip(q["c"],q["w"]))
        def inside(P,x,y):
            c_=False
            for (x1,y1),(x2,y2) in zip(P,P[1:]+P[:1]):
                if (y1>y)!=(y2>y) and x<(x2-x1)*(y-y1)/(y2-y1)+x1: c_=not c_
            return c_
        R_=E+2+max(0,1-e)*30
        body=[(cx-4.5,by_+3),(cx-4.2,by_+8),(cx-3,by_+11.5),(cx-.5,by_+14.2),(cx+4,by_+16.2),(R_,by_+17.5),(R_,by_-4),(cx+4,by_-4)]
        belly=[(cx-1.5,by_+3),(cx-1.2,by_+8),(cx,by_+11),(cx+2.5,by_+13.2),(E+9,by_+14.6),(E+9,by_+3)]
        for y in range(EH):
            for x in range(E):
                if inside(body,x+.5,y+.5):
                    low=not inside(body,x+.5,y+1.5)
                    c=q["d"] if low else bl if inside(belly,x+.5,y+.5) else q["c"]
                    if q["spot"] and c==q["c"] and (round(x-cx),round(y-by_)) in((-4,8),(-4,9),(-3,11),(8,12)): c=q["spot"]
                    p(x,y,c)
        for sd in(-1,1):
            for j,(oy,a0,ln) in enumerate(((2,.62,8),(5,.12,8),(8,-.35,7))):
                a=a0+sd*th+(.32 if sd<0 else 0)+.09*math.sin(f*.55+j*1.1)-(.5*(1-min(e,1)))-.3*heat+sd*shake*.2
                sx,sy=rot(cx,cy,th,sd*9.5,oy-6); n1,n2=sd*math.sin(a),math.cos(a)
                pts=[(sx+sd*i*math.cos(a),sy-i*math.sin(a)-(i/ln)**2*1.5) for i in range(ln)]
                for i in(3,5,7):
                    if i<ln:
                        gx,gy=pts[i]
                        for u in(1,2): p(gx-n1*u+sd*.5*u*math.cos(a),gy-n2*u,q["g2"])
                        p(gx+n1*2,gy+n2*2,q["g2"])
                for gx,gy in pts: p(gx,gy,q["g"]); p(gx+n1,gy+n2,q["g"])
                p(pts[-1][0]+sd*.6,pts[-1][1]-1,q["g2"])
        wear.neck_at_the_edge(p,cx,cy,th)
        was=im.copy(); sprite(HEAD,cx,cy,th,SPH)
        sh=tuple(int(v*.86) for v in q["d"])   # shadow where the head overlaps the tail
        for x in range(E):
            col=[y for y in range(EH) if im.getpixel((x,y))!=was.getpixel((x,y))]
            if col and col[0]>0 and was.getpixel((x,col[0]-1)) in(tc,q["g2"],q["g"]) and x>cx-6: p(x,col[0]-1,sh)
        wear.hat_at_the_edge(p,cx,cy,th,E,EH)
        for u in(-6.5,6.5):   # eyes stay upright blocks, only their places tilt
            x,y=rot(cx,cy,th,u,-.5); x,y=round(x)+gaze[0],round(y)+gaze[1]
            if shut:   # squeezed
                s=1 if u<0 else -1
                p(x-s,y-1,q["eye"]); p(x,y,q["eye"]); p(x+s,y,q["eye"]); p(x-s,y+1,q["eye"])
            elif hot:
                for i in range(-2,3): p(x+i,y,q["eye"])
                for i in(-1,0,1): p(x+i,y+1,q["eye"])
            elif f in(19,20,30): [p(x+i,y+1,q["eye"]) for i in(-1,0,1)]
            else:
                for i in(-1,0,1):
                    for j in(-1,0,1): p(x+i,y+j,q["eye"])
                p(x-1,y-1,WH)
            x,y=rot(cx,cy,th,u*1.32,2.4); p(x,y,q["cheek"]); p(x-1,y,q["cheek"])
        if wear.worn("face"):
            (a_,b_),(c_,d_)=((round(v) for v in rot(cx,cy,th,u,-.5)) for u in(-6.5,6.5))
            if wear.worn("face")=="glasses":
                for i in range(4,c_-a_-3): p(a_+i,b_-1+(d_-b_)*i/(c_-a_),wear.FRAME)
            for x,y,own in((a_,b_,not wear.MIRRORED[0]),(c_,d_,wear.MIRRORED[0])):
                if own or wear.worn("face")=="glasses": wear.lens(p,x,y,wear.worn("face"))
                if own and wear.worn("face")=="monocle": wear.chain(p,x,y)
        x,y=rot(cx,cy,th,0,1.7); x,y=round(x),round(y)
        if hot:
            for a_ in range(5): p(x-2+a_,y+(a_+int(f)//3)%2,q["m"])
            for u_,d in((-9,0),(8,4)) if heat>.6 else ():   # sweat runs down both temples and drips off
                k=(int(f)+d)%9; a_,b_=rot(cx,cy,th,u_,-3)
                if k<7: p(a_-(k>4),b_+k*1.5,SWEAT); p(a_-(k>4),b_+k*1.5+1,SWEAT)
            for a_,d in((-8,0),(-2,4)) if heat>.6 else ():   # steam
                k=(int(f)+d)%9
                if k<6 and e>=1:
                    for i in range(2 if k<4 else 1):
                        for j in range(2): p(cx-8+a_+i+(k//2)%2,cy-8-k*1.6+j,(196,196,204))
        elif mouth:   # about the news
            for u,v in {"sad":((-2,1),(-1,0),(0,0),(1,0),(2,1)),"o":((0,0),(1,0),(0,1),(1,1)),"smile":((-2,0),(-1,1),(0,1),(1,1),(2,0)),"flat":((-1,1),(0,1),(1,1))}[mouth]: p(x+u,y+v,q["m"])
        elif 16<=f<34:   # happy open mouth once it has seen us
            for a_,b_,w_ in((-2,0,5),(-2,1,5),(-1,2,3)):
                for i in range(w_): p(x+a_+i,y+b_,q["m"])
            p(x,y+2,q["g2"]); p(x+1,y+2,q["g2"])
        else:
            for u,v in((-2,0),(-1,1),(0,1),(1,1),(2,0)): p(x+u,y+v,q["m"])
    # the app draws its own paws until the body follows them, see export_sprites.py
    for k,y in enumerate((38,45) if paws and (scene or e>.3) else ()):   # paws curl in from behind the edge, first in and last out
        w=round(5*min(ease((f-5-k)/2.5),ease((42-k-f)/2.5)))
        for j,row in enumerate(PAW):
            for i in range(w):
                if row[i]!=".": p(E-w+i,y+j,flush(q[row[i]],.4*heat))
        dk=tuple(int(v*.86) for v in q["d"])
        if w>=3 and e>.3:   # contour lifts the paw off the body
            for j in(1,2): p(E-w-1,y+j,dk)
            for i in range(1,w): p(E-w+i,y-1,dk); p(E-w+i,y+4,dk)
            p(E-w,y,dk); p(E-w,y+3,dk)
    if not scene: return im   # sprite only: no bezel, no cursor
    for y in range(EH):
        for x in range(E,EW): im.putpixel((x,y),(92,94,102) if x==E else (58,59,66) if x<E+6 else (18,18,20))
    t=ease(f/6) if f<30 else 1-ease((f-35)/6)
    mx,my=round(20+(E-5-20)*t),round(20+31*t)
    for j,row in enumerate(CUR):
        for i,k in enumerate(row):
            if k!=".": p(mx+i,my+j,(20,20,22) if k=="k" else WH)
    return im
if __name__=="__main__":
    T=[edge(MORPHS[0],f).resize((EW*Z,EH*Z),0) for f in range(FR)]
    out=Path(__file__).parent/"gifs"; out.mkdir(exist_ok=True)
    T[0].save(out/"edge-peek.gif",save_all=True,append_images=T[1:],duration=100,loop=0)
