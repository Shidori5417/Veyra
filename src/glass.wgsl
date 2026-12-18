@group(0) @binding(0) var layer: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var<uniform> state: vec4f;
@vertex fn vs(@builtin(vertex_index) i:u32)->@builtin(position) vec4f {
 return vec4f(f32((i<<1u)&2u)*2.-1.,f32(i&2u)*2.-1.,0.,1.);
}
fn disk(d:f32,r:f32)->f32{return 1.-smoothstep(r-1.,r+1.,d);}
fn glow(x:f32)->f32{return exp(-x*x);}
@fragment fn fs(@builtin(position) pos:vec4f)->@location(0) vec4f{
 let base=vec2f(1432,944);
 let scale=min(state.x/base.x,state.y/base.y);
 let uv=(pos.xy-state.xy*.5)/(base*scale)+.5;
 let p=uv*vec2f(1432,944);
 let d=p-vec2f(716,299);
 let r=length(d);
 var col=mix(vec3f(.945,.946,.998),vec3f(.091,.098,.145),state.w);
 col+=vec3f(-.075,-.067,.01)*glow(r/330.);
 let a=state.z;
 let wave=max(0.,sin(a*3.14159));
 let rings=abs(fract((r-8.-wave*25.)/46.)-.5)*46.;
 col+=mix(vec3f(-.073,-.061,0.),vec3f(.09,.09,.17),state.w)*glow(rings/1.1)*(1.-smoothstep(170.,465.,r));
 col+=vec3f(-.43,-.31,.02)*glow(max(0.,length(d-vec2f(0,38))-126.)/55.);
 let q=d/(169.+wave*6.);
 let l=length(q);
 let rim=glow((l-.953)/.036);
 var glass=vec3f(.116,.127,.94)+vec3f(.29,.2,.13)*glow(length(q+vec2f(.55,.86))/.56);
 glass+=vec3f(.37,.08,.1)*glow(length(q-vec2f(.9,-.57))/.47);
 glass+=vec3f(-.12,.72,.13)*glow(length(q-vec2f(0,1.12))/.57);
 glass+=vec3f(.25,.33,.2)*glow((l-.92)/.075)+vec3f(.28,.21,.2)*rim;
 glass+=vec3f(.48)*glow((l-.986)/.009)-vec3f(.22)*glow((l-.971)/.012);
 let shine=vec2f(dot(q,vec2f(.78,-.63)),dot(q,vec2f(.63,.78))+.83);
 glass+=vec3f(.65)*glow(length(shine*vec2f(2.7,12.)));
 glass=mix(vec3f(.53,.59,.72)+glass*.32,glass,a);
 col=mix(col,glass,disk(l*169.,169.));
 let b=q*169.;
 let bar=length(b-vec2f(0.,clamp(b.y,-54.,-5.)));
 let arc=select(length(vec2f(abs(b.x)-32.,b.y+33.)),abs(length(b-vec2f(0.,6.))-50.),b.y-6. >= -1.219*abs(b.x));
 col=mix(col,vec3f(1.),disk(min(arc,bar),7.6));
 let over=textureSample(layer,samp,uv);
 return vec4f(col*(1.-over.a)+over.rgb,1.);
}
