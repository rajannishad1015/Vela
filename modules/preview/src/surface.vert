#version 330 core
layout(location=0) in vec3 pos;
layout(location=1) in vec3 normal;
layout(location=2) in mat4 model;
layout(location=6) in vec4 paint;
layout(location=7) in vec4 props;
layout(location=8) in vec2 uv;
layout(location=9) in float protection;
out float maskWeight;
out vec2 UV;
uniform mat4 vp;
out vec3 P,N;
flat out vec4 color,info;
void main(){
 P=(model*vec4(pos,1.)).xyz;
 N=transpose(inverse(mat3(model)))*normal;
 maskWeight=protection; UV=uv; color=paint;info=props;
 gl_Position=vp*vec4(P,1.);
}
