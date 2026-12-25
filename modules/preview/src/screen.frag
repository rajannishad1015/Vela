#version 330 core
// Lighting estimate on the visible layer. Misses retain the environment pass.
uniform sampler2D sceneColor, sceneData, sceneDepth, sky;
uniform mat4 vp, inverseVP;
uniform vec3 eye,effects;
uniform vec4 envParams;
uniform vec2 activeSize;
out vec4 frag;
vec3 world(vec2 q,float depth){
 vec4 p=inverseVP*vec4(q*2.-1.,depth*2.-1.,1.);
 return p.xyz/p.w;
}
vec3 skyColor(vec3 d){
 vec2 uv=vec2(.5-(atan(d.y,d.x)+envParams.x)*.15915494,.5-asin(clamp(d.z,-1.,1.))*.31830989);
 vec3 c=textureLod(sky,uv,0.).rgb*envParams.y;
 return pow(c/(.95+.56*c),vec3(.45455));
}
const vec2 spiral[8]=vec2[8](vec2(.09,0),vec2(-.114,.109),vec2(.022,-.24),vec2(.19,.248),vec2(-.41,-.072),vec2(.422,-.27),vec2(-.15,.57),vec2(-.32,-.657));
bool outside(vec2 p){return any(greaterThan(abs(p-.5),vec2(.4999)));}
void main(){
 vec2 uv=gl_FragCoord.xy/activeSize;
 ivec2 px=ivec2(gl_FragCoord.xy);
 float z=texelFetch(sceneDepth,px,0).r;
 if(z>=1.){
    frag=vec4(skyColor(normalize(world(uv,.7)-eye)),1.);
    return;
 }
 vec3 c=texelFetch(sceneColor,px,0).rgb;
 if(effects==vec3(0.)){frag=vec4(c,1.);return;}
 vec4 data=texelFetch(sceneData,px,0);
 vec3 n=normalize(data.xyz*2.-1.);
 vec3 p=world(uv,z),dir=normalize(p-eye);
 float dist=length(p-eye);
 float ao=0.;
 vec3 indirect=vec3(0.);
 if(effects.x+effects.z>0.){
    // Paired visibility and one diffuse bounce use the same depth taps.
    // A fixed four-way rotation spreads taps without changing the pattern over time.
    vec2 flip=vec2(ivec2(px.x,px.y)&1)*2.-1.;
    for(int i=0;i<8;i++){
        ivec2 s=px+ivec2(round(spiral[i]*flip*26.));
        if(any(lessThan(s,ivec2(0)))||any(greaterThanEqual(s,ivec2(activeSize))))continue;
        float d=texelFetch(sceneDepth,s,0).r;
        if(d>=1.)continue;
        vec3 ray=world((vec2(s)+.5)/activeSize,d)-p;
        float r2=dot(ray,ray);
        vec3 l=ray*inversesqrt(max(1e-12,r2));
        float w=max(0.,dot(n,l)-.065)*max(0.,1.-r2/(.009*dist*dist));
        ao+=w;
        if(effects.z>0. && w>0.){
            vec3 other=texelFetch(sceneData,s,0).rgb*2.-1.;
            vec3 incoming=texelFetch(sceneColor,s,0).rgb;
            indirect+=incoming*incoming*w*max(0.,-dot(other,l));
        }
    }
    c=c*(1.-min(.54,ao*.144*effects.x))+.154*effects.z*indirect*(.18+c);
 }
 if(effects.y>0. && data.a>.035){
    vec3 ray=reflect(dir,n);
    vec4 origin=vp*vec4(p+n*dist*.00095,1.);
    vec4 stepClip=vp*vec4(ray*dist,0.);
    float prev=0.;
    for(int i=1;i<=20;i++){
        float t=float(i)*(.004+.0024*float(i));
        vec4 clip=origin+stepClip*t;
        if(clip.w<=0.)break;
        vec3 ndc=clip.xyz/clip.w*.5+.5;
        if(outside(ndc.xy)||ndc.z>=1.||ndc.z<=0.)break;
        float hit=textureLod(sceneDepth,ndc.xy,0.).r;
        if(ndc.z>hit){
            float a=prev,b=t;
            for(int j=0;j<4;j++){
                float mid=.5*(a+b);
                vec4 m=origin+stepClip*mid;
                vec3 q=m.xyz/m.w*.5+.5;
                float dz=textureLod(sceneDepth,q.xy,0.).r;
                if(q.z>dz){b=mid;ndc=q;hit=dz;}else a=mid;
            }
            float error=length(world(ndc.xy,hit)-world(ndc.xy,ndc.z))/dist;
            vec2 edge=smoothstep(vec2(0.),vec2(.067),.5-abs(ndc.xy-.5));
            float weight=effects.y*data.a*edge.x*edge.y*(1.-smoothstep(.009,.07,error));
            vec3 rn=textureLod(sceneData,ndc.xy,0.).xyz*2.-1.;
            weight*=smoothstep(0.,.21,-dot(rn,ray));
            c=mix(c,textureLod(sceneColor,ndc.xy,0.).rgb,weight);
            break;
        }
        prev=t;
    }
 }
 frag=vec4(c,1.);
}
