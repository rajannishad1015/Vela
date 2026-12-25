#version 330 core
in vec3 P,N;
in vec2 UV;
in float maskWeight;
uniform sampler2D albedoMap,normalMap,opaqueFrame;
uniform vec4 mapping;
uniform vec3 optics;
uniform int features,weightMode;
uniform vec2 activeSize;
vec3 perturb(vec3 n,vec2 uv,vec3 tangentNormal){
 vec3 x=dFdx(P),y=dFdy(P);
 vec2 a=dFdx(uv),b=dFdy(uv);
 float det=a.x*b.y-a.y*b.x;
 vec3 t=(x*b.y-y*a.y)*sign(det);
 t-=n*dot(n,t);
 if(dot(t,t)<1e-24)return n;
 t=normalize(t);
 vec3 bt=cross(n,t)*sign(det);
 vec3 q=tangentNormal*2.-1.;
 return normalize(mat3(t,bt,n)*vec3(q.xy*optics.x,max(.001,q.z)));
}
flat in vec4 color,info;
uniform vec3 eye,sun,light[4],energy[4];
uniform int count,preset,selected;
uniform mat4 shadowVP;
uniform sampler2DShadow shadow;
layout(location=0) out vec4 frag;
#ifdef IBL
layout(location=1) out vec4 properties;
uniform sampler2D sky;
uniform vec4 envParams;
uniform vec3 irradiance[6];
vec3 diffuseSky(vec3 n){
 vec2 cs=vec2(cos(envParams.x),sin(envParams.x));
 n.xy=mat2(cs,vec2(-cs.y,cs.x))*n.xy;
 vec3 w=n*n;
 return envParams.y*(w.x*irradiance[n.x>0.?0:1]+w.y*irradiance[n.y>0.?2:3]+w.z*irradiance[n.z>0.?4:5]);
}
vec3 specularSky(vec3 d,float rough){
 vec2 uv=vec2(.5-(atan(d.y,d.x)+envParams.x)*.15915494,.5-asin(clamp(d.z,-1.,1.))*.31830989);
 return textureLod(sky,uv,rough*envParams.w).rgb*envParams.y;
}
#endif
float visibility(vec3 n){
 vec3 q=(shadowVP*vec4(P,1.)).xyz*.5+.5;
 if(any(greaterThan(abs(q-.5),vec3(.499))))return 1.;
 q.z-=.00062+.0012*(1.-max(0.,dot(n,sun)));
 vec2 t=1./vec2(textureSize(shadow,0));
#ifdef IBL
 if(envParams.z<.001)return texture(shadow,q);
 float sum=0.;
 vec2 offset=vec2(.707,.707);
 const mat2 stepDir=mat2(-.737,.675,-.675,-.737);
 for(int i=0;i<16;i++){
    float radius=sqrt((float(i)+.5)/16.)*3.5*envParams.z;
    sum+=texture(shadow,q+vec3(t*offset*radius,0.));
    offset=stepDir*offset;
 }
 return sum/16.;
#else
 float v=0.;
 for(int i=-1;i<=1;i++)for(int j=-1;j<=1;j++)
 v+=texture(shadow,q+vec3(vec2(i,j)*t*1.4,0.));
 return v/9.;
#endif
}
void main(){
 int id=int(info.y);
 if(preset==4){frag=vec4(float(id%256),float(id/256),0.,255.)/255.;return;}
 vec3 n=normalize(N),v=normalize(eye-P);
 if(!gl_FrontFacing)n=-n;
 bool dusk=preset==3;
 vec3 base=pow(color.rgb,vec3(2.2));
 float metal=color.a,rough=max(info.x,.04);
 bool optical=(features&4)!=0 && preset!=1 && preset!=2;
 if(features!=0 && preset!=1 && preset!=2){
  vec2 uv=UV*mapping.xy+mapping.zw;
  vec2 tex=vec2(uv.x,1.-uv.y);
  if((features&1)!=0) base*=texture(albedoMap,tex).rgb;
  if((features&2)!=0) n=perturb(n,uv,texture(normalMap,tex).xyz);
  if(optical)metal=0.;
 }
 if(preset==1){base=vec3(.67,.65,.61);metal=0.;rough=.64;}
 vec3 R=reflect(-v,n);
 float fres=pow(1.-max(0.,dot(v,n)),4.);
 float occ=visibility(n);
 vec3 amb=mix(vec3(.24,.20,.18),vec3(.57,.64,.73),n.z*.5+.5);
 if(dusk)amb*=vec3(.24,.34,.58);
#ifdef IBL
 amb=diffuseSky(n)*(dusk?.39:.87);
#endif
 float diff=max(0.,dot(n,sun));
 vec3 warm=vec3(0.);
 if(preset!=1)for(int i=0;i<count;i++){
  vec3 L=light[i]-P;
  warm+=energy[i]/(.12+dot(L,L))*max(dot(n,normalize(L)),0.);
 }
 vec3 key=(dusk?vec3(.42,.29,.2):vec3(1.30,1.15,.96))*occ;
 vec3 env=mix(vec3(.06,.055,.05),vec3(.69,.82,1.),smoothstep(-.23,.65,R.z));
 float w=.025+rough*.23;
 float strip=smoothstep(.59-w,.59+w,R.z)*(1.-smoothstep(.75-w,.75+w,R.z));
 env+=vec3(1.8*strip+.9*smoothstep(.78-w,.87+w,-R.x))*(1.-rough);
#ifdef IBL
 env=specularSky(R,rough);
 float strength=(.13+.59*metal+.46*fres)*pow(1.-rough,2.);
 if(optical)strength=.055+.53*fres;
 if(info.z>0.||id==selected)strength=0.;
 properties=vec4(.5+.5*n,clamp(strength,0.,1.));
#endif
 vec3 spec=mix(vec3(.036),base,metal);
 vec3 f=mix(spec,vec3(.9),fres*(1.-rough*.7));
 vec3 c=base*(1.-metal*.92)*(amb*(.65+.35*occ)+key*diff+warm);
 c+=f*(env*(.5+.5*occ)*(dusk?.55:1.)+key*pow(max(0.,dot(R,sun)),mix(240.,4.,rough))*(1.-rough)*4.);
 if(info.z>0. && preset!=1)c+=base*info.z;
 c=pow(c/(.88+.32*c),vec3(1./2.2));
 if(preset==1)c=vec3(dot(c,vec3(.28,.6,.12)))*vec3(1.,.99,.97);
 if(preset==2)c=vec3(.18,.25,.32);
 if(optical){
  float eta=optics.z;
  float f0=(eta-1.)/(eta+1.);
  f0*=f0;
  float incidence=clamp(dot(n,v),0.,1.);
  float F=f0+(1.-f0)*pow(1.-incidence,5.);
  vec3 ray=refract(-v,n,1./eta);
  vec2 shift=vec2(dot(ray+v,normalize(dFdx(P))),dot(ray+v,normalize(dFdy(P))));
  vec2 size=vec2(textureSize(opaqueFrame,0));
  vec2 at=clamp(gl_FragCoord.xy+shift*6.,vec2(1.),activeSize-1.)/size;
  vec2 blur=vec2(rough*5.)/size;
  vec3 behind=texture(opaqueFrame,at).rgb*.5+
     .125*(texture(opaqueFrame,at+vec2(blur.x,0)).rgb+texture(opaqueFrame,at-vec2(blur.x,0)).rgb+
     texture(opaqueFrame,at+vec2(0,blur.y)).rgb+texture(opaqueFrame,at-vec2(0,blur.y)).rgb);
  vec3 reflected=pow(env*(dusk?.52:.9),vec3(.4545));
  c=mix(c,mix(behind*sqrt(base),reflected,F),optics.y);
 }
 if(id==selected && weightMode==0)c=mix(c,vec3(.06,.94,.84),.38+.6*fres);
 if(id==selected && weightMode==1)c=clamp(1.5-abs(4.*maskWeight-vec3(3.,2.,1.)),0.,1.)*(.65+.35*abs(dot(n,v)));
 else if(id==selected && maskWeight>0.)c=mix(c,vec3(.14,.065,.26)+c*.16,.88*maskWeight);
 frag=vec4(c,info.w>.5 && !optical && id!=selected && preset!=2 ? .17+fres*.57 : 1.);
}
