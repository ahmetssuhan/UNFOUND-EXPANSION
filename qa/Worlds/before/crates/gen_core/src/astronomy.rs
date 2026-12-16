//! X63 / MX-93 — Simplified NOAA Solar & Lunar Ephemeris for Parallel Earth skies.
use crate::*;

#[derive(Clone,Copy,Debug)]
pub struct SkyEphemeris{
    pub sun_dir:Vec3,
    pub sun_elev_deg:f32,
    pub sun_azim_deg:f32,
    pub moon_dir:Vec3,
    pub moon_phase:f32,
}

/// MX-93: Compute realistic sun/moon unit direction vectors from day-of-year (1..366),
/// local solar hour (0..24), and geographic latitude in degrees (-75..75).
pub fn evaluate_ephemeris(day_of_year:f32,hour:f32,lat_deg:f32)->SkyEphemeris{
    let gamma=TAU/365.0*(day_of_year-1.0+(hour-12.0)/24.0);
    // Solar declination (Spencer 1971 approximation)
    let decl=0.006918-0.399912*gamma.cos()+0.070257*gamma.sin()
        -0.006758*(2.0*gamma).cos()+0.000907*(2.0*gamma).sin();
    let lat=lat_deg.to_radians();
    let ha=((hour-12.0)*15.0).to_radians();
    let sin_elev=(lat.sin()*decl.sin()+lat.cos()*decl.cos()*ha.cos()).clamp(-1.0,1.0);
    let elev=sin_elev.asin();
    let cos_az=((decl.sin()-lat.sin()*sin_elev)/(lat.cos()*elev.cos().max(1e-4))).clamp(-1.0,1.0);
    let mut az=cos_az.acos();
    if ha>0.0{az=TAU-az;}
    let ce=elev.cos();
    let sun_dir=vec3(az.sin()*ce,elev.sin(),-az.cos()*ce).normalize_or_zero();
    // Lunar synodic phase 29.53 days
    let moon_age=(day_of_year+hour/24.0).rem_euclid(29.530588);
    let moon_phase=0.5*(1.0-(moon_age/29.530588*TAU).cos());
    let m_az=az+(moon_age/29.530588)*TAU;
    let m_el=(0.42+0.25*(m_az*0.5).sin()).clamp(-0.6,1.2);
    let moon_dir=vec3(m_az.sin()*m_el.cos(),m_el.sin(),-m_az.cos()*m_el.cos()).normalize_or_zero();
    SkyEphemeris{sun_dir,sun_elev_deg:elev.to_degrees(),sun_azim_deg:az.to_degrees(),moon_dir,moon_phase}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn noaa_equinox_noon_elevation(){
        let e=evaluate_ephemeris(80.0,12.0,41.0); // Spring equinox Istanbul ~49 deg noon
        assert!((e.sun_elev_deg-49.0).abs()<4.5,"unexpected equinox elevation {}",e.sun_elev_deg);
        assert!((e.sun_dir.length()-1.0).abs()<1e-4);
    }
}
