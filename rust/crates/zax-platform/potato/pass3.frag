#version 300 es

precision highp float;
precision highp int;

struct UBO {
    mat4x4 MVP;
    vec4 SourceSize;
    vec4 OriginalSize;
    vec4 OriginalFeedbackSize;
    vec4 OutputSize;
    vec4 FinalViewportSize;
    vec4 DerezedPassSize;
    int FrameDirection;
    uint FrameCount;
    float HSM_RESOLUTION_DEBUG_ON;
    float HSM_SINDEN_BORDER_ON;
    float HSM_SINDEN_BORDER_OPACITY;
    float HSM_SINDEN_BORDER_BRIGHTNESS;
    float HSM_SINDEN_AMBIENT_LIGHTING;
    float HSM_SINDEN_BORDER_THICKNESS;
    float HSM_SINDEN_BORDER_EMPTY_TUBE_COMPENSATION;
    float HSM_CACHE_GRAPHICS_ON;
    float HSM_CACHE_UPDATE_INDICATOR_MODE;
    float HSM_GLOBAL_GRAPHICS_BRIGHTNESS;
    float HSM_STATIC_LAYERS_GAMMA;
    float HSM_AMBIENT_LIGHTING_OPACITY;
    float HSM_AMBIENT1_OPACITY;
    float HSM_AMBIENT2_OPACITY;
    float HSM_AMBIENT_LIGHTING_SWAP_IMAGE_MODE;
    float HSM_AMBIENT1_HUE;
    float HSM_AMBIENT1_SATURATION;
    float HSM_AMBIENT1_VALUE;
    float HSM_AMBIENT1_CONTRAST;
    float HSM_AMBIENT1_SCALE_KEEP_ASPECT;
    float HSM_AMBIENT1_SCALE_INHERIT_MODE;
    float HSM_AMBIENT1_SCALE;
    float HSM_AMBIENT1_SCALE_X;
    float HSM_AMBIENT1_ROTATE;
    float HSM_AMBIENT1_MIRROR_HORZ;
    float HSM_AMBIENT1_POS_INHERIT_MODE;
    float HSM_AMBIENT1_POSITION_X;
    float HSM_AMBIENT1_POSITION_Y;
    float HSM_AMBIENT1_DITHERING_SAMPLES;
    float HSM_AMBIENT2_HUE;
    float HSM_AMBIENT2_SATURATION;
    float HSM_AMBIENT2_VALUE;
    float HSM_AMBIENT2_CONTRAST;
    float HSM_AMBIENT2_SCALE_KEEP_ASPECT;
    float HSM_AMBIENT2_SCALE_INHERIT_MODE;
    float HSM_AMBIENT2_SCALE;
    float HSM_AMBIENT2_SCALE_X;
    float HSM_AMBIENT2_ROTATE;
    float HSM_AMBIENT2_MIRROR_HORZ;
    float HSM_AMBIENT2_POS_INHERIT_MODE;
    float HSM_AMBIENT2_POSITION_X;
    float HSM_AMBIENT2_POSITION_Y;
    float HSM_VIEWPORT_ZOOM;
    float HSM_VIEWPORT_POSITION_X;
    float HSM_VIEWPORT_POSITION_Y;
    float HSM_VIEWPORT_ZOOM_MASK;
    float HSM_FLIP_VIEWPORT_VERTICAL;
    float HSM_FLIP_VIEWPORT_HORIZONTAL;
    float HSM_FLIP_CORE_VERTICAL;
    float HSM_FLIP_CORE_HORIZONTAL;
    float HSM_ROTATE_CORE_IMAGE;
    float HSM_ASPECT_RATIO_ORIENTATION;
    float HSM_ASPECT_RATIO_MODE;
    float HSM_ASPECT_RATIO_EXPLICIT;
    float HSM_INT_SCALE_MODE;
    float HSM_INT_SCALE_MULTIPLE_OFFSET;
    float HSM_INT_SCALE_MULTIPLE_OFFSET_LONG;
    float HSM_INT_SCALE_MAX_HEIGHT;
    float HSM_VERTICAL_PRESET;
    float HSM_NON_INTEGER_SCALE;
    float HSM_USE_PHYSICAL_SIZE_FOR_NON_INTEGER;
    float HSM_PHYSICAL_MONITOR_ASPECT_RATIO;
    float HSM_PHYSICAL_MONITOR_DIAGONAL_SIZE;
    float HSM_PHYSICAL_SIM_TUBE_DIAGONAL_SIZE;
    float HSM_USE_IMAGE_FOR_PLACEMENT;
    float HSM_PLACEMENT_IMAGE_USE_HORIZONTAL;
    float HSM_PLACEMENT_IMAGE_MODE;
    float HSM_NON_INTEGER_SCALE_OFFSET;
    float HSM_USE_SNAP_TO_CLOSEST_INT_SCALE;
    float HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE;
    float HSM_SCREEN_POSITION_X;
    float HSM_SCREEN_POSITION_Y;
    float HSM_CROP_MODE;
    float HSM_CROP_PERCENT_ZOOM;
    float HSM_CROP_PERCENT_TOP;
    float HSM_CROP_PERCENT_BOTTOM;
    float HSM_CROP_PERCENT_LEFT;
    float HSM_CROP_PERCENT_RIGHT;
    float HSM_CROP_BLACK_THRESHOLD;
    float HSM_SCANLINE_DIRECTION;
    float HSM_CORE_RES_SAMPLING_MULT_SCANLINE_DIR;
    float HSM_DOWNSAMPLE_BLUR_SCANLINE_DIR;
    float HSM_CORE_RES_SAMPLING_MULT_OPPOSITE_DIR;
    float HSM_DOWNSAMPLE_BLUR_OPPOSITE_DIR;
    float HSM_CORE_RES_SAMPLING_SHIFT_OPPOSITE_DIR;
    float HSM_INTERLACE_TRIGGER_RES;
    float HSM_INTERLACE_MODE;
    float HSM_INTERLACE_EFFECT_SMOOTHNESS_INTERS;
    float HSM_INTERLACE_SCANLINE_EFFECT;
    float iscans;
    float vga_mode;
    float hiscan;
    float HSM_FAKE_SCANLINE_MODE;
    float HSM_FAKE_SCANLINE_OPACITY;
    float HSM_FAKE_SCANLINE_RES_MODE;
    float HSM_FAKE_SCANLINE_RES;
    float HSM_FAKE_SCANLINE_INT_SCALE;
    float HSM_FAKE_SCANLINE_ROLL;
    float HSM_FAKE_SCANLINE_CURVATURE;
    float HSM_FAKE_SCANLINE_BRIGHTNESS_CUTOFF;
    float HSM_DUALSCREEN_MODE;
    float HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE;
    float HSM_DUALSCREEN_CORE_IMAGE_SWAP_SCREENS;
    float HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET;
    float HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION;
    float HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE;
    float HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS;
    float HSM_2ND_SCREEN_ASPECT_RATIO_MODE;
    float HSM_2ND_SCREEN_INDEPENDENT_SCALE;
    float HSM_2ND_SCREEN_SCALE_OFFSET;
    float HSM_2ND_SCREEN_POS_X;
    float HSM_2ND_SCREEN_POS_Y;
    float HSM_2ND_SCREEN_CROP_PERCENT_ZOOM;
    float HSM_2ND_SCREEN_CROP_PERCENT_TOP;
    float HSM_2ND_SCREEN_CROP_PERCENT_BOTTOM;
    float HSM_2ND_SCREEN_CROP_PERCENT_LEFT;
    float HSM_2ND_SCREEN_CROP_PERCENT_RIGHT;
    float HSM_CURVATURE_MODE;
    float HSM_CURVATURE_2D_SCALE_LONG_AXIS;
    float HSM_CURVATURE_2D_SCALE_SHORT_AXIS;
    float HSM_CURVATURE_3D_RADIUS;
    float HSM_CURVATURE_3D_VIEW_DIST;
    float HSM_CURVATURE_3D_TILT_ANGLE_X;
    float HSM_CURVATURE_3D_TILT_ANGLE_Y;
    float HSM_CRT_CURVATURE_SCALE;
    float HSM_SIGNAL_NOISE_ON;
    float HSM_SIGNAL_NOISE_AMOUNT;
    float HSM_SIGNAL_NOISE_BLACK_LEVEL;
    float HSM_SIGNAL_NOISE_SIZE_MODE;
    float HSM_SIGNAL_NOISE_SIZE_MULT;
    float HSM_SIGNAL_NOISE_TYPE;
    float HSM_ANTI_FLICKER_ON;
    float HSM_ANTI_FLICKER_THRESHOLD;
    float HSM_AB_COMPARE_SHOW_MODE;
    float HSM_AB_COMPARE_AREA;
    float HSM_AB_COMPARE_FREEZE_CRT_TUBE;
    float HSM_AB_COMPARE_FREEZE_GRAPHICS;
    float HSM_AB_COMPARE_SPLIT_AREA;
    float HSM_AB_COMPARE_SPLIT_POSITION;
    float HSM_SHOW_PASS_INDEX;
    float HSM_SHOW_PASS_ALPHA;
    float HSM_SHOW_PASS_APPLY_SCREEN_COORD;
    float HSM_SCREEN_VIGNETTE_ON;
    float HSM_SCREEN_VIGNETTE_DUALSCREEN_VIS_MODE;
    float HSM_SCREEN_VIGNETTE_STRENGTH;
    float HSM_SCREEN_VIGNETTE_POWER;
    float HSM_SCREEN_VIGNETTE_IN_REFLECTION;
    float HSM_MONOCHROME_MODE;
    float HSM_MONOCHROME_BRIGHTNESS;
    float HSM_MONOCHROME_GAMMA;
    float HSM_MONOCHROME_HUE_OFFSET;
    float HSM_MONOCHROME_SATURATION;
    float HSM_MONOCHROME_DUALSCREEN_VIS_MODE;
    float HSM_SCREEN_REFLECTION_SCALE;
    float HSM_SCREEN_REFLECTION_POS_X;
    float HSM_SCREEN_REFLECTION_POS_Y;
    float HSM_TUBE_DIFFUSE_MODE;
    float HSM_TUBE_DIFFUSE_IMAGE_DUALSCREEN_VIS_MODE;
    float HSM_TUBE_OPACITY;
    float HSM_TUBE_DIFFUSE_IMAGE_AMOUNT;
    float HSM_TUBE_DIFFUSE_IMAGE_HUE;
    float HSM_TUBE_DIFFUSE_IMAGE_COLORIZE_ON;
    float HSM_TUBE_DIFFUSE_IMAGE_SATURATION;
    float HSM_TUBE_DIFFUSE_IMAGE_BRIGHTNESS;
    float HSM_TUBE_DIFFUSE_IMAGE_GAMMA;
    float HSM_TUBE_DIFFUSE_IMAGE_AMBIENT_LIGHTING;
    float HSM_TUBE_DIFFUSE_IMAGE_AMBIENT2_LIGHTING;
    float HSM_TUBE_DIFFUSE_IMAGE_SCALE;
    float HSM_TUBE_DIFFUSE_IMAGE_SCALE_X;
    float HSM_TUBE_DIFFUSE_IMAGE_ROTATION;
    float HSM_TUBE_EMPTY_THICKNESS;
    float HSM_TUBE_EMPTY_THICKNESS_X_SCALE;
    float HSM_TUBE_DIFFUSE_FORCE_ASPECT;
    float HSM_TUBE_EXPLICIT_ASPECT;
    float HSM_SCREEN_CORNER_RADIUS_SCALE;
    float HSM_TUBE_COLORED_GEL_IMAGE_ON;
    float HSM_TUBE_COLORED_GEL_IMAGE_DUALSCREEN_VIS_MODE;
    float HSM_TUBE_COLORED_GEL_IMAGE_MULTIPLY_AMOUNT;
    float HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_AMOUNT;
    float HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_BRIGHTNESS;
    float HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_VIGNETTE;
    float HSM_TUBE_COLORED_GEL_IMAGE_TRANSPARENCY_THRESHOLD;
    float HSM_TUBE_COLORED_GEL_IMAGE_ADDITIVE_AMOUNT;
    float HSM_SHOW_CRT_ON_TOP_OF_COLORED_GEL;
    float HSM_TUBE_SHADOW_IMAGE_ON;
    float HSM_TUBE_SHADOW_IMAGE_OPACITY;
    float HSM_TUBE_SHADOW_IMAGE_SCALE_X;
    float HSM_TUBE_SHADOW_IMAGE_SCALE_Y;
    float HSM_TUBE_SHADOW_IMAGE_POS_X;
    float HSM_TUBE_SHADOW_IMAGE_POS_Y;
    float HSM_TUBE_SHADOW_CURVATURE_SCALE;
    float HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT_LIGHTING;
    float HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT2_LIGHTING;
    float HSM_TUBE_COLORED_GEL_IMAGE_FAKE_SCANLINE_AMOUNT;
    float HSM_TUBE_COLORED_GEL_IMAGE_SCALE;
    float HSM_TUBE_COLORED_GEL_IMAGE_FLIP_HORIZONTAL;
    float HSM_TUBE_COLORED_GEL_IMAGE_FLIP_VERTICAL;
    float HSM_TUBE_STATIC_REFLECTION_IMAGE_ON;
    float HSM_TUBE_STATIC_REFLECTION_IMAGE_DUALSCREEN_VIS_MODE;
    float HSM_TUBE_STATIC_REFLECTION_IMAGE_OPACITY;
    float HSM_TUBE_STATIC_OPACITY_DIFFUSE_MULTIPLY;
    float HSM_TUBE_STATIC_BLACK_LEVEL;
    float HSM_TUBE_STATIC_AMBIENT_LIGHTING;
    float HSM_TUBE_STATIC_AMBIENT2_LIGHTING;
    float HSM_TUBE_STATIC_SCALE;
    float HSM_TUBE_STATIC_SCALE_X;
    float HSM_TUBE_STATIC_POS_X;
    float HSM_TUBE_STATIC_POS_Y;
    float HSM_TUBE_STATIC_SHADOW_OPACITY;
    float HSM_TUBE_STATIC_DITHER_SAMPLES;
    float HSM_TUBE_STATIC_DITHER_DISTANCE;
    float HSM_TUBE_STATIC_DITHER_AMOUNT;
    float HSM_CRT_BLEND_MODE;
    float HSM_CRT_BLEND_AMOUNT;
    float HSM_CRT_SCREEN_BLEND_MODE;
    float HSM_GLOBAL_CORNER_RADIUS;
    float HSM_TUBE_BLACK_EDGE_CORNER_RADIUS_SCALE;
    float HSM_TUBE_BLACK_EDGE_SHARPNESS;
    float HSM_TUBE_BLACK_EDGE_CURVATURE_SCALE;
    float HSM_TUBE_BLACK_EDGE_THICKNESS;
    float HSM_TUBE_BLACK_EDGE_THICKNESS_X_SCALE;
    float HSM_BZL_USE_INDEPENDENT_SCALE;
    float HSM_BZL_INDEPENDENT_SCALE;
    float HSM_BZL_USE_INDEPENDENT_CURVATURE;
    float HSM_BZL_INDEPENDENT_CURVATURE_SCALE_LONG_AXIS;
    float HSM_BZL_INDEPENDENT_CURVATURE_SCALE_SHORT_AXIS;
    float HSM_BZL_OPACITY;
    float HSM_BZL_BLEND_MODE;
    float HSM_BZL_WIDTH;
    float HSM_BZL_HEIGHT;
    float HSM_BZL_SCALE_OFFSET;
    float HSM_BZL_INNER_CURVATURE_SCALE;
    float HSM_BZL_INNER_CORNER_RADIUS_SCALE;
    float HSM_BZL_OUTER_CURVATURE_SCALE;
    float HSM_BZL_INNER_EDGE_THICKNESS;
    float HSM_BZL_INNER_EDGE_SHARPNESS;
    float HSM_BZL_OUTER_CORNER_RADIUS_SCALE;
    float HSM_BZL_INNER_EDGE_SHADOW;
    float HSM_BZL_COLOR_HUE;
    float HSM_BZL_COLOR_SATURATION;
    float HSM_BZL_COLOR_VALUE;
    float HSM_BZL_NOISE;
    float HSM_BZL_BRIGHTNESS;
    float HSM_BZL_BRIGHTNESS_MULT_TOP;
    float HSM_BZL_BRIGHTNESS_MULT_BOTTOM;
    float HSM_BZL_BRIGHTNESS_MULT_SIDES;
    float HSM_BZL_BRIGHTNESS_MULT_SIDE_LEFT;
    float HSM_BZL_BRIGHTNESS_MULT_SIDE_RIGHT;
    float HSM_BZL_HIGHLIGHT;
    float HSM_BZL_INNER_EDGE_HIGHLIGHT;
    float HSM_BZL_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_BZL_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_FRM_USE_INDEPENDENT_COLOR;
    float HSM_FRM_COLOR_HUE;
    float HSM_FRM_COLOR_SATURATION;
    float HSM_FRM_COLOR_VALUE;
    float HSM_FRM_NOISE;
    float HSM_FRM_OUTER_CURVATURE_SCALE;
    float HSM_FRM_THICKNESS;
    float HSM_FRM_THICKNESS_SCALE_X;
    float HSM_FRM_OUTER_POS_Y;
    float HSM_FRM_INNER_EDGE_THICKNESS;
    float HSM_FRM_INNER_EDGE_HIGHLIGHT;
    float HSM_FRM_OUTER_EDGE_THICKNESS;
    float HSM_FRM_OUTER_EDGE_SHADING;
    float HSM_FRM_OUTER_CORNER_RADIUS;
    float HSM_BZL_OUTER_POSITION_Y;
    float HSM_FRM_SHADOW_OPACITY;
    float HSM_FRM_SHADOW_WIDTH;
    float HSM_REFLECT_CORNER_FADE;
    float HSM_REFLECT_CORNER_INNER_SPREAD;
    float HSM_REFLECT_CORNER_OUTER_SPREAD;
    float HSM_REFLECT_CORNER_ROTATION_OFFSET_TOP;
    float HSM_REFLECT_CORNER_ROTATION_OFFSET_BOTTOM;
    float HSM_REFLECT_CORNER_SPREAD_FALLOFF;
    float HSM_REFLECT_CORNER_FADE_DISTANCE;
    float HSM_REFLECT_GLOBAL_AMOUNT;
    float HSM_REFLECT_GLOBAL_GAMMA_ADJUST;
    float HSM_REFLECT_BEZEL_INNER_EDGE_AMOUNT;
    float HSM_REFLECT_BEZEL_INNER_EDGE_FULLSCREEN_GLOW;
    float HSM_REFLECT_FRAME_INNER_EDGE_AMOUNT;
    float HSM_REFLECT_FRAME_INNER_EDGE_SHARPNESS;
    float HSM_REFLECT_SHOW_TUBE_FX_AMOUNT;
    float HSM_REFLECT_DIRECT_AMOUNT;
    float HSM_REFLECT_DIFFUSED_AMOUNT;
    float HSM_REFLECT_FULLSCREEN_GLOW;
    float HSM_REFLECT_FULLSCREEN_GLOW_GAMMA;
    float HSM_REFLECT_FADE_AMOUNT;
    float HSM_REFLECT_RADIAL_FADE_WIDTH;
    float HSM_REFLECT_RADIAL_FADE_HEIGHT;
    float HSM_REFLECT_LATERAL_OUTER_FADE_POSITION;
    float HSM_REFLECT_LATERAL_OUTER_FADE_DISTANCE;
    float HSM_REFLECT_NOISE_AMOUNT;
    float HSM_REFLECT_NOISE_SAMPLES;
    float HSM_REFLECT_NOISE_SAMPLE_DISTANCE;
    float HSM_REFLECT_BLUR_NUM_SAMPLES;
    float HSM_REFLECT_BLUR_FALLOFF_DISTANCE;
    float HSM_REFLECT_BLUR_MIN;
    float HSM_REFLECT_BLUR_MAX;
    float HSM_REFLECT_MASK_IMAGE_AMOUNT;
    float HSM_REFLECT_MASK_FOLLOW_LAYER;
    float HSM_REFLECT_MASK_FOLLOW_MODE;
    float HSM_REFLECT_MASK_BRIGHTNESS;
    float HSM_REFLECT_MASK_BLACK_LEVEL;
    float HSM_REFLECT_MASK_MIPMAPPING_BLEND_BIAS;
    float HSM_GLASS_BORDER_ON;
    float HSM_REFLECT_VIGNETTE_AMOUNT;
    float HSM_REFLECT_VIGNETTE_SIZE;
    float HSM_POTATO_SHOW_BG_OVER_SCREEN;
    float HSM_POTATO_COLORIZE_CRT_WITH_BG;
    float HSM_POTATO_COLORIZE_BRIGHTNESS;
    float HSM_STANDARD_DECAL_SCALE_WITH_FRAME;
    float HSM_STANDARD_TOP_SCALE_WITH_FRAME;
    float HSM_BG_LAYER_ORDER;
    float HSM_VIEWPORT_VIGNETTE_LAYER_ORDER;
    float HSM_CRT_LAYER_ORDER;
    float HSM_DEVICE_LAYER_ORDER;
    float HSM_DEVICELED_LAYER_ORDER;
    float HSM_CAB_GLASS_LAYER_ORDER;
    float HSM_DECAL_LAYER_ORDER;
    float HSM_LED_LAYER_ORDER;
    float HSM_TOP_LAYER_ORDER;
    float HSM_CUTOUT_ASPECT_MODE;
    float HSM_CUTOUT_EXPLICIT_ASPECT;
    float HSM_CUTOUT_FOLLOW_LAYER;
    float HSM_CUTOUT_FOLLOW_FULL_USES_ZOOM;
    float HSM_CUTOUT_SCALE;
    float HSM_CUTOUT_SCALE_X;
    float HSM_CUTOUT_CORNER_RADIUS;
    float HSM_CUTOUT_POS_X;
    float HSM_CUTOUT_POS_Y;
    float HSM_BG_OPACITY;
    float HSM_BG_HUE;
    float HSM_BG_COLORIZE_ON;
    float HSM_BG_SATURATION;
    float HSM_BG_BRIGHTNESS;
    float HSM_BG_GAMMA;
    float HSM_BG_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_BG_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_BG_APPLY_AMBIENT_IN_ADD_MODE;
    float HSM_BG_BLEND_MODE;
    float HSM_BG_SOURCE_MATTE_TYPE;
    float HSM_BG_MASK_MODE;
    float HSM_BG_CUTOUT_MODE;
    float HSM_BG_DUALSCREEN_VIS_MODE;
    float HSM_BG_FOLLOW_LAYER;
    float HSM_BG_FOLLOW_MODE;
    float HSM_BG_FOLLOW_FULL_USES_ZOOM;
    float HSM_BG_FILL_MODE;
    float HSM_BG_SPLIT_PRESERVE_CENTER;
    float HSM_BG_SPLIT_REPEAT_WIDTH;
    float HSM_BG_SCALE;
    float HSM_BG_SCALE_X;
    float HSM_BG_POS_X;
    float HSM_BG_POS_Y;
    float HSM_BG_WRAP_MODE;
    float HSM_BG_MIPMAPPING_BLEND_BIAS;
    float HSM_VIEWPORT_VIGNETTE_OPACITY;
    float HSM_VIEWPORT_VIGNETTE_MASK_MODE;
    float HSM_VIEWPORT_VIGNETTE_CUTOUT_MODE;
    float HSM_VIEWPORT_VIGNETTE_FOLLOW_LAYER;
    float HSM_VIEWPORT_VIGNETTE_SCALE;
    float HSM_VIEWPORT_VIGNETTE_SCALE_X;
    float HSM_VIEWPORT_VIGNETTE_POS_X;
    float HSM_VIEWPORT_VIGNETTE_POS_Y;
    float HSM_LED_OPACITY;
    float HSM_LED_HUE;
    float HSM_LED_COLORIZE_ON;
    float HSM_LED_SATURATION;
    float HSM_LED_BRIGHTNESS;
    float HSM_LED_GAMMA;
    float HSM_LED_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_LED_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_LED_APPLY_AMBIENT_IN_ADD_MODE;
    float HSM_LED_BLEND_MODE;
    float HSM_LED_SOURCE_MATTE_TYPE;
    float HSM_LED_MASK_MODE;
    float HSM_LED_CUTOUT_MODE;
    float HSM_LED_DUALSCREEN_VIS_MODE;
    float HSM_LED_FOLLOW_LAYER;
    float HSM_LED_FOLLOW_MODE;
    float HSM_LED_FOLLOW_FULL_USES_ZOOM;
    float HSM_LED_FILL_MODE;
    float HSM_LED_SPLIT_PRESERVE_CENTER;
    float HSM_LED_SPLIT_REPEAT_WIDTH;
    float HSM_LED_SCALE;
    float HSM_LED_SCALE_X;
    float HSM_LED_POS_X;
    float HSM_LED_POS_Y;
    float HSM_LED_MIPMAPPING_BLEND_BIAS;
    float HSM_DEVICE_OPACITY;
    float HSM_DEVICE_HUE;
    float HSM_DEVICE_COLORIZE_ON;
    float HSM_DEVICE_SATURATION;
    float HSM_DEVICE_BRIGHTNESS;
    float HSM_DEVICE_GAMMA;
    float HSM_DEVICE_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_DEVICE_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_DEVICE_APPLY_AMBIENT_IN_ADD_MODE;
    float HSM_DEVICE_BLEND_MODE;
    float HSM_DEVICE_SOURCE_MATTE_TYPE;
    float HSM_DEVICE_MASK_MODE;
    float HSM_DEVICE_CUTOUT_MODE;
    float HSM_DEVICE_DUALSCREEN_VIS_MODE;
    float HSM_DEVICE_FOLLOW_LAYER;
    float HSM_DEVICE_FOLLOW_MODE;
    float HSM_DEVICE_FOLLOW_FULL_USES_ZOOM;
    float HSM_DEVICE_FILL_MODE;
    float HSM_DEVICE_SPLIT_PRESERVE_CENTER;
    float HSM_DEVICE_SPLIT_REPEAT_WIDTH;
    float HSM_DEVICE_SCALE;
    float HSM_DEVICE_SCALE_X;
    float HSM_DEVICE_POS_X;
    float HSM_DEVICE_POS_Y;
    float HSM_DEVICE_MIPMAPPING_BLEND_BIAS;
    float HSM_DEVICELED_OPACITY;
    float HSM_DEVICELED_HUE;
    float HSM_DEVICELED_COLORIZE_ON;
    float HSM_DEVICELED_SATURATION;
    float HSM_DEVICELED_BRIGHTNESS;
    float HSM_DEVICELED_GAMMA;
    float HSM_DEVICELED_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_DEVICELED_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_DEVICELED_APPLY_AMBIENT_IN_ADD_MODE;
    float HSM_DEVICELED_BLEND_MODE;
    float HSM_DEVICELED_SOURCE_MATTE_TYPE;
    float HSM_DEVICELED_MASK_MODE;
    float HSM_DEVICELED_CUTOUT_MODE;
    float HSM_DEVICELED_DUALSCREEN_VIS_MODE;
    float HSM_DEVICELED_FOLLOW_LAYER;
    float HSM_DEVICELED_FOLLOW_MODE;
    float HSM_DEVICELED_FOLLOW_FULL_USES_ZOOM;
    float HSM_DEVICELED_FILL_MODE;
    float HSM_DEVICELED_SPLIT_PRESERVE_CENTER;
    float HSM_DEVICELED_SPLIT_REPEAT_WIDTH;
    float HSM_DEVICELED_SCALE;
    float HSM_DEVICELED_SCALE_X;
    float HSM_DEVICELED_POS_X;
    float HSM_DEVICELED_POS_Y;
    float HSM_DEVICELED_MIPMAPPING_BLEND_BIAS;
    float HSM_FRM_OPACITY;
    float HSM_FRM_BLEND_MODE;
    float HSM_FRM_TEXTURE_OPACITY;
    float HSM_FRM_TEXTURE_BLEND_MODE;
    float HSM_DECAL_OPACITY;
    float HSM_DECAL_HUE;
    float HSM_DECAL_COLORIZE_ON;
    float HSM_DECAL_SATURATION;
    float HSM_DECAL_BRIGHTNESS;
    float HSM_DECAL_GAMMA;
    float HSM_DECAL_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_DECAL_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_DECAL_APPLY_AMBIENT_IN_ADD_MODE;
    float HSM_DECAL_BLEND_MODE;
    float HSM_DECAL_SOURCE_MATTE_TYPE;
    float HSM_DECAL_MASK_MODE;
    float HSM_DECAL_CUTOUT_MODE;
    float HSM_DECAL_DUALSCREEN_VIS_MODE;
    float HSM_DECAL_FOLLOW_LAYER;
    float HSM_DECAL_FOLLOW_MODE;
    float HSM_DECAL_FOLLOW_FULL_USES_ZOOM;
    float HSM_DECAL_FILL_MODE;
    float HSM_DECAL_SPLIT_PRESERVE_CENTER;
    float HSM_DECAL_SPLIT_REPEAT_WIDTH;
    float HSM_DECAL_SCALE;
    float HSM_DECAL_SCALE_X;
    float HSM_DECAL_POS_X;
    float HSM_DECAL_POS_Y;
    float HSM_DECAL_MIPMAPPING_BLEND_BIAS;
    float HSM_CAB_GLASS_OPACITY;
    float HSM_CAB_GLASS_HUE;
    float HSM_CAB_GLASS_COLORIZE_ON;
    float HSM_CAB_GLASS_SATURATION;
    float HSM_CAB_GLASS_BRIGHTNESS;
    float HSM_CAB_GLASS_GAMMA;
    float HSM_CAB_GLASS_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_CAB_GLASS_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_CAB_GLASS_APPLY_AMBIENT_IN_ADD_MODE;
    float HSM_CAB_GLASS_BLEND_MODE;
    float HSM_CAB_GLASS_SOURCE_MATTE_TYPE;
    float HSM_CAB_GLASS_MASK_MODE;
    float HSM_CAB_GLASS_CUTOUT_MODE;
    float HSM_CAB_GLASS_DUALSCREEN_VIS_MODE;
    float HSM_CAB_GLASS_FOLLOW_LAYER;
    float HSM_CAB_GLASS_FOLLOW_MODE;
    float HSM_CAB_GLASS_FOLLOW_FULL_USES_ZOOM;
    float HSM_CAB_GLASS_FILL_MODE;
    float HSM_CAB_GLASS_SPLIT_PRESERVE_CENTER;
    float HSM_CAB_GLASS_SPLIT_REPEAT_WIDTH;
    float HSM_CAB_GLASS_SCALE;
    float HSM_CAB_GLASS_SCALE_X;
    float HSM_CAB_GLASS_POS_X;
    float HSM_CAB_GLASS_POS_Y;
    float HSM_CAB_GLASS_MIPMAPPING_BLEND_BIAS;
    float HSM_TOP_OPACITY;
    float HSM_TOP_HUE;
    float HSM_TOP_COLORIZE_ON;
    float HSM_TOP_SATURATION;
    float HSM_TOP_BRIGHTNESS;
    float HSM_TOP_GAMMA;
    float HSM_TOP_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_TOP_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_TOP_APPLY_AMBIENT_IN_ADD_MODE;
    float HSM_TOP_BLEND_MODE;
    float HSM_TOP_SOURCE_MATTE_TYPE;
    float HSM_TOP_MASK_MODE;
    float HSM_TOP_CUTOUT_MODE;
    float HSM_TOP_DUALSCREEN_VIS_MODE;
    float HSM_TOP_FOLLOW_LAYER;
    float HSM_TOP_FOLLOW_MODE;
    float HSM_TOP_FOLLOW_FULL_USES_ZOOM;
    float HSM_TOP_FILL_MODE;
    float HSM_TOP_SPLIT_PRESERVE_CENTER;
    float HSM_TOP_SPLIT_REPEAT_WIDTH;
    float HSM_TOP_SCALE;
    float HSM_TOP_SCALE_X;
    float HSM_TOP_POS_X;
    float HSM_TOP_POS_Y;
    float HSM_TOP_MIRROR_WRAP;
    float HSM_TOP_MIPMAPPING_BLEND_BIAS;
    float HSM_RENDER_SIMPLE_MODE;
    float HSM_RENDER_SIMPLE_MASK_TYPE;
    float HSM_LAYERING_DEBUG_MASK_MODE;
    float HSM_INTRO_LOGO_BLEND_MODE;
    float HSM_INTRO_LOGO_FLIP_VERTICAL;
    float HSM_INTRO_NOISE_BLEND_MODE;
    float HSM_INTRO_NOISE_HOLD;
    float HSM_INTRO_NOISE_FADE_OUT;
    float HSM_INTRO_SOLID_BLACK_HOLD;
    float HSM_INTRO_SOLID_BLACK_FADE_OUT;
    float HSM_INTRO_SOLID_COLOR_BLEND_MODE;
    float HSM_INTRO_LOGO_OVER_SOLID_COLOR;
    float HSM_INTRO_LOGO_PLACEMENT;
    float HSM_INTRO_LOGO_HEIGHT;
    float HSM_INTRO_LOGO_POS_X;
    float HSM_INTRO_LOGO_POS_Y;
    float HSM_INTRO_WHEN_TO_SHOW;
    float HSM_INTRO_SPEED;
    float HSM_INTRO_LOGO_WAIT;
    float HSM_INTRO_LOGO_FADE_IN;
    float HSM_INTRO_LOGO_HOLD;
    float HSM_INTRO_LOGO_FADE_OUT;
    float HSM_INTRO_SOLID_COLOR_HUE;
    float HSM_INTRO_SOLID_COLOR_SAT;
    float HSM_INTRO_SOLID_COLOR_VALUE;
    float HSM_INTRO_SOLID_COLOR_HOLD;
    float HSM_INTRO_SOLID_COLOR_FADE_OUT;
    float GAMMA_INPUT;
    float gamma_out;
    float post_br;
    float post_br_affect_black_level;
    float m_glow;
    float m_glow_low;
    float m_glow_high;
    float m_glow_dist;
    float m_glow_mask;
    float smask_mit;
    float bmask;
    float bmask1_;
    float hmask1_;
    float glow;
    float bloom;
    float mask_bloom;
    float bloom_dist;
    float halation;
    float TATE;
    float IOS;
    float HSM_OVERSCAN_RASTER_BLOOM_ON;
    float HSM_OVERSCAN_RASTER_BLOOM_MODE;
    float HSM_OVERSCAN_RASTER_BLOOM_AMOUNT;
    float HSM_OVERSCAN_RASTER_BLOOM_NEUTRAL_RANGE;
    float HSM_OVERSCAN_RASTER_BLOOM_NEUTRAL_RANGE_CENTER;
    float HSM_OVERSCAN_AMOUNT;
    float HSM_OVERSCAN_X;
    float HSM_OVERSCAN_Y;
    float prescalex;
    float c_shape;
    float sborder;
    float csize;
    float bsize1_;
    float warpX;
    float warpY;
    float gamma_c;
    float brightboost;
    float brightboost1_;
    float clips;
    float blendMode;
    float gsl;
    float scanline1_;
    float scanline2_;
    float beam_min;
    float beam_max;
    float tds;
    float beam_size;
    float vertmask;
    float scans;
    float scan_falloff;
    float spike;
    float ssharp;
    float ring;
    float no_scanlines;
    float scangamma;
    float rolling_scan;
    float h_sharp;
    float s_sharp;
    float smart_ei;
    float ei_limit;
    float sth;
    float barspeed;
    float barintensity;
    float bardir;
    float shadowMask;
    float maskstr;
    float mcut;
    float maskboost;
    float masksize;
    float mask_zoom;
    float mzoom_sh;
    float masksizeautothreshold;
    float maskDark;
    float maskLight;
    float mask_gamma;
    float slotmask;
    float slotmask1_;
    float slotwidth;
    float double_slot;
    float slotms;
    float smoothmask;
    float mshift;
    float mask_layout;
    float GDV_DECONVERGENCE_ON;
    float decons;
    float deconrr;
    float deconrg;
    float deconrb;
    float deconrry;
    float deconrgy;
    float deconrby;
    float deconsmooth;
    float dctypex;
    float dctypey;
    float dcscalemode;
    float GDV_NOISE_ON;
    float addnoised;
    float noisetype;
    float noiseresd;
    float noiseresd4kmult;
    float g_grade_on;
    float g_Dark_to_Dim;
    float g_GCompress;
    float wp_temperature;
    float g_analog;
    float g_digital;
    float g_sfixes;
    float g_MD_Pal;
    float g_SMS_bl;
    float g_CRT_br;
    float g_CRT_bg;
    float g_CRT_bb;
    float g_CRT_rf;
    float g_CRT_sl;
    float g_satr;
    float g_satg;
    float g_satb;
    float AS;
    float asat;
    float hcrt_h_size;
    float hcrt_v_size;
    float hcrt_h_cent;
    float hcrt_v_cent;
    float hcrt_pin_phase;
    float hcrt_pin_amp;
};
struct Push {
    float g_signal_type;
    float g_crtgamut;
    float g_space_out;
    float g_hue_degrees;
    float g_U_SHIFT;
    float g_V_SHIFT;
    float g_U_MUL;
    float g_V_MUL;
    float g_CRT_b;
    float g_CRT_c;
    float g_CRT_l;
    float g_lum_fix;
    float g_sat;
    float g_vibr;
    float g_lum;
    float g_cntrst;
    float g_mid;
    float g_lift;
    float blr;
    float blg;
    float blb;
    float wlr;
    float wlg;
    float wlb;
    float rg;
    float rb;
    float gr;
    float gb;
    float br;
    float bg;
};
float FOLLOW_MODE_SCALE_AND_POS = 0.0;

float FOLLOW_MODE_EXACT = 0.0;

float NEGATIVE_CROP_EXPAND_MULTIPLIER = 0.0;

float MAX_NEGATIVE_CROP = 0.0;

float DEFAULT_SCREEN_ASPECT = 0.0;

float DEFAULT_BEZEL_ASPECT = 0.0;

vec2 DEFAULT_SCREEN_SCALE = vec2(0.0);

vec2 DEFAULT_BEZEL_SCALE = vec2(0.0);

int INFOCACHE_MAX_INDEX = 0;

bool CACHE_INFO_CHANGED = false;

float CURRENT_FRAME_FROM_CACHE_INFO = 0.0;

float TUBE_DIFFUSE_MASK = 0.0;

float TUBE_MASK = 0.0;

float BEZEL_MASK = 0.0;

float INSIDE_BEZEL_MASK = 0.0;

float OUTSIDE_TUBE_MASK_FOR_IMAGE = 0.0;

float FRAME_MASK = 0.0;

float FRAME_MASK_FOR_IMAGE = 0.0;

float OUTSIDE_BEZEL_MASK = 0.0;

float OUTSIDE_FRAME_MASK_FOR_IMAGE = 0.0;

float OUTSIDE_FRAME_MASK = 0.0;

float CUTOUT_MASK = 0.0;

float SCREEN_INDEX = 0.0;

float SCREEN_ASPECT = 0.0;

vec2 SCREEN_SCALE = vec2(0.0);

vec2 SCREEN_SCALE_WITH_ZOOM = vec2(0.0);

vec2 SCREEN_POS_OFFSET = vec2(0.0);

vec2 SCREEN_SCALE_2ND_SCREEN = vec2(0.0);

vec2 SCREEN_POS_OFFSET_1ST_SCREEN = vec2(0.0);

vec2 SCREEN_POS_OFFSET_2ND_SCREEN = vec2(0.0);

vec2 VIEWPORT_SCALE = vec2(0.0);

vec2 VIEWPORT_POS = vec2(0.0);

vec2 TUBE_SCALE = vec2(0.0);

vec2 TUBE_DIFFUSE_SCALE = vec2(0.0);

float TUBE_DIFFUSE_ASPECT = 0.0;

vec2 TUBE_DIFFUSE_SCALE_1ST_SCREEN = vec2(0.0);

vec2 TUBE_DIFFUSE_SCALE_2ND_SCREEN = vec2(0.0);

vec2 FRAME_SCALE = vec2(0.0);

vec2 BEZEL_OUTSIDE_SCALE = vec2(0.0);

vec2 BACKGROUND_SCALE = vec2(0.0);

vec2 LED_SCALE = vec2(0.0);

vec2 DEVICE_SCALE = vec2(0.0);

vec2 DEVICELED_SCALE = vec2(0.0);

vec2 DECAL_SCALE = vec2(0.0);

vec2 CAB_GLASS_SCALE = vec2(0.0);

vec2 TOP_IMAGE_SCALE = vec2(0.0);

float AVERAGE_LUMA = 0.0;

float USE_VERTICAL_SCANLINES = 0.0;

float SAMPLING_SCANLINE_DIR_MULT = 0.0;

float SAMPLING_OPPOSITE_DIR_MULT = 0.0;

vec2 CORE_SIZE = vec2(0.0);

vec2 ROTATED_CORE_ORIGINAL_SIZE = vec2(0.0);

vec2 ROTATED_CORE_PREPPED_SIZE = vec2(0.0);

vec2 ROTATED_DEREZED_SIZE = vec2(0.0);

vec2 CROPPED_UNROTATED_SIZE = vec2(0.0);

vec2 CROPPED_UNROTATED_SIZE_WITH_RES_MULT = vec2(0.0);

vec2 CROPPED_ROTATED_SIZE = vec2(0.0);

vec2 CROPPED_ROTATED_SIZE_WITH_RES_MULT = vec2(0.0);

vec2 CROPPED_ROTATED_SIZE_WITH_RES_MULT_FEEDBACK = vec2(0.0);

vec2 SAMPLE_AREA_START_PIXEL_COORD = vec2(0.0);

vec2 SCREEN_SIZE = vec2(0.0);

vec2 VIEWPORT_UNSCALED_COORD = vec2(0.0);

vec2 SCREEN_COORD = vec2(0.0);

vec2 TUBE_COORD = vec2(0.0);

vec2 TUBE_DIFFUSE_COORD = vec2(0.0);

vec2 TUBE_DIFFUSE_COORD_MIXED_POS = vec2(0.0);

vec2 BEZEL_OUTSIDE_COORD = vec2(0.0);

vec2 BACKGROUND_COORD = vec2(0.0);

vec2 DEVICE_COORD = vec2(0.0);

vec2 DEVICELED_COORD = vec2(0.0);

vec2 LED_COORD = vec2(0.0);

vec2 DECAL_COORD = vec2(0.0);

vec2 CAB_GLASS_COORD = vec2(0.0);

vec2 TOP_IMAGE_COORD = vec2(0.0);

vec2 SCREEN_CURVED_COORD = vec2(0.0);

vec2 TUBE_CURVED_COORD = vec2(0.0);

vec2 TUBE_DIFFUSE_CURVED_COORD = vec2(0.0);

vec2 BEZEL_OUTSIDE_CURVED_COORD = vec2(0.0);

vec2 FRAME_OUTSIDE_CURVED_COORD = vec2(0.0);

vec2 BACKGROUND_CURVED_COORD = vec2(0.0);

vec2 LED_CURVED_COORD = vec2(0.0);

vec2 DEVICE_CURVED_COORD = vec2(0.0);

vec2 DEVICELED_CURVED_COORD = vec2(0.0);

vec2 DECAL_CURVED_COORD = vec2(0.0);

vec2 CAB_GLASS_CURVED_COORD = vec2(0.0);

vec2 TOP_IMAGE_CURVED_COORD = vec2(0.0);

float HSM_RESOLUTION_DEBUG_ON = 0.0;

layout(std140) uniform UBO_block_0Fragment { UBO _group_0_binding_0_fs; };

float HSM_GLOBAL_GRAPHICS_BRIGHTNESS = 0.0;

float HSM_STATIC_LAYERS_GAMMA = 0.0;

float HSM_AMBIENT_LIGHTING_OPACITY = 0.0;

float HSM_AMBIENT1_OPACITY = 0.0;

float HSM_AMBIENT2_OPACITY = 0.0;

float HSM_AMBIENT_LIGHTING_SWAP_IMAGE_MODE = 0.0;

float HSM_SINDEN_BORDER_ON = 0.0;

float HSM_SINDEN_BORDER_BRIGHTNESS = 0.0;

float HSM_SINDEN_BORDER_THICKNESS = 0.0;

float HSM_SINDEN_BORDER_EMPTY_TUBE_COMPENSATION = 0.0;

float HSM_VIEWPORT_ZOOM = 0.0;

float HSM_VIEWPORT_ZOOM_MASK = 0.0;

float HSM_VIEWPORT_POSITION_X = 0.0;

float HSM_VIEWPORT_POSITION_Y = 0.0;

float HSM_FLIP_VIEWPORT_VERTICAL = 0.0;

float HSM_FLIP_VIEWPORT_HORIZONTAL = 0.0;

float HSM_FLIP_CORE_VERTICAL = 0.0;

float HSM_FLIP_CORE_HORIZONTAL = 0.0;

float HSM_ROTATE_CORE_IMAGE = 0.0;

float HSM_ASPECT_RATIO_ORIENTATION = 0.0;

float HSM_ASPECT_RATIO_MODE = 0.0;

float HSM_ASPECT_RATIO_EXPLICIT = 0.0;

float HSM_VERTICAL_PRESET = 0.0;

float HSM_INT_SCALE_MAX_HEIGHT = 0.0;

float HSM_NON_INTEGER_SCALE = 0.0;

float HSM_USE_PHYSICAL_SIZE_FOR_NON_INTEGER = 0.0;

float HSM_PHYSICAL_MONITOR_ASPECT_RATIO = 0.0;

float HSM_PHYSICAL_MONITOR_DIAGONAL_SIZE = 0.0;

float HSM_PHYSICAL_SIM_TUBE_DIAGONAL_SIZE = 0.0;

float HSM_USE_IMAGE_FOR_PLACEMENT = 0.0;

float HSM_PLACEMENT_IMAGE_USE_HORIZONTAL = 0.0;

float HSM_PLACEMENT_IMAGE_MODE = 0.0;

float HSM_NON_INTEGER_SCALE_OFFSET = 0.0;

float HSM_USE_SNAP_TO_CLOSEST_INT_SCALE = 0.0;

float HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE = 0.0;

float HSM_SCREEN_POSITION_X = 0.0;

float HSM_SCREEN_POSITION_Y = 0.0;

float HSM_CROP_MODE = 0.0;

float HSM_CROP_PERCENT_ZOOM = 0.0;

float HSM_CROP_PERCENT_TOP = 0.0;

float HSM_CROP_PERCENT_BOTTOM = 0.0;

float HSM_CROP_PERCENT_LEFT = 0.0;

float HSM_CROP_PERCENT_RIGHT = 0.0;

float HSM_CROP_BLACK_THRESHOLD = 0.0;

float HSM_CORE_RES_SAMPLING_MULT_SCANLINE_DIR = 0.0;

float HSM_DOWNSAMPLE_BLUR_SCANLINE_DIR = 0.0;

float HSM_CORE_RES_SAMPLING_MULT_OPPOSITE_DIR = 0.0;

float HSM_DOWNSAMPLE_BLUR_OPPOSITE_DIR = 0.0;

float HSM_SCANLINE_DIRECTION = 0.0;

float HSM_USE_GEOM = 0.0;

float HSM_CURVATURE_MODE = 0.0;

float HSM_CURVATURE_3D_RADIUS = 0.0;

float HSM_CURVATURE_3D_VIEW_DIST = 0.0;

float HSM_CURVATURE_3D_TILT_ANGLE_X = 0.0;

float HSM_CURVATURE_3D_TILT_ANGLE_Y = 0.0;

float HSM_CRT_CURVATURE_SCALE = 0.0;

float HSM_CACHE_GRAPHICS_ON = 0.0;

float HSM_CACHE_UPDATE_INDICATOR_MODE = 0.0;

float HSM_AB_COMPARE_SHOW_MODE = 0.0;

float HSM_AB_COMPARE_AREA = 0.0;

float HSM_AB_COMPARE_SPLIT_POSITION = 0.0;

float HSM_AB_COMPARE_FREEZE_CRT_TUBE = 0.0;

float HSM_AB_COMPARE_FREEZE_GRAPHICS = 0.0;

float HSM_SHOW_PASS_INDEX = 0.0;

float HSM_SHOW_PASS_APPLY_SCREEN_COORD = 0.0;

float HSM_SHOW_PASS_ALPHA = 0.0;

float HSM_SCREEN_VIGNETTE_DUALSCREEN_VIS_MODE = 0.0;

float HSM_MONOCHROME_DUALSCREEN_VIS_MODE = 0.0;

float HSM_TUBE_DIFFUSE_MODE = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_AMOUNT = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_DUALSCREEN_VIS_MODE = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_COLORIZE_ON = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_HUE = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_SATURATION = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_BRIGHTNESS = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_GAMMA = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_AMBIENT_LIGHTING = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_AMBIENT2_LIGHTING = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_SCALE = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_SCALE_X = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_ROTATION = 0.0;

float HSM_TUBE_SHADOW_IMAGE_ON = 0.0;

float HSM_TUBE_SHADOW_IMAGE_OPACITY = 0.0;

float HSM_TUBE_SHADOW_IMAGE_POS_X = 0.0;

float HSM_TUBE_SHADOW_IMAGE_POS_Y = 0.0;

float HSM_TUBE_SHADOW_IMAGE_SCALE_X = 0.0;

float HSM_TUBE_SHADOW_IMAGE_SCALE_Y = 0.0;

float HSM_TUBE_SHADOW_CURVATURE_SCALE = 0.0;

float HSM_TUBE_STATIC_REFLECTION_IMAGE_ON = 0.0;

float HSM_TUBE_STATIC_REFLECTION_IMAGE_DUALSCREEN_VIS_MODE = 0.0;

float HSM_TUBE_STATIC_REFLECTION_IMAGE_OPACITY = 0.0;

float HSM_TUBE_STATIC_OPACITY_DIFFUSE_MULTIPLY = 0.0;

float HSM_TUBE_STATIC_BLACK_LEVEL = 0.0;

float HSM_TUBE_STATIC_AMBIENT_LIGHTING = 0.0;

float HSM_TUBE_STATIC_AMBIENT2_LIGHTING = 0.0;

float HSM_TUBE_STATIC_SCALE = 0.0;

float HSM_TUBE_STATIC_SCALE_X = 0.0;

float HSM_TUBE_STATIC_POS_X = 0.0;

float HSM_TUBE_STATIC_POS_Y = 0.0;

float HSM_TUBE_STATIC_SHADOW_OPACITY = 0.0;

float HSM_TUBE_STATIC_DITHER_SAMPLES = 0.0;

float HSM_TUBE_STATIC_DITHER_DISTANCE = 0.0;

float HSM_TUBE_STATIC_DITHER_AMOUNT = 0.0;

float HSM_TUBE_OPACITY = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_ON = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_SCALE = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_FLIP_HORIZONTAL = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_FLIP_VERTICAL = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_DUALSCREEN_VIS_MODE = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_MULTIPLY_AMOUNT = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_ADDITIVE_AMOUNT = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_AMOUNT = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_TRANSPARENCY_THRESHOLD = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_BRIGHTNESS = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_VIGNETTE = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_FAKE_SCANLINE_AMOUNT = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT_LIGHTING = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT2_LIGHTING = 0.0;

float HSM_SHOW_CRT_ON_TOP_OF_COLORED_GEL = 0.0;

float HSM_DUALSCREEN_MODE = 0.0;

float HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE = 0.0;

float HSM_DUALSCREEN_CORE_IMAGE_SWAP_SCREENS = 0.0;

float HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET = 0.0;

float HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION = 0.0;

float HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE = 0.0;

float HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS = 0.0;

float HSM_2ND_SCREEN_ASPECT_RATIO_MODE = 0.0;

float HSM_2ND_SCREEN_INDEPENDENT_SCALE = 0.0;

float HSM_2ND_SCREEN_SCALE_OFFSET = 0.0;

float HSM_2ND_SCREEN_POS_X = 0.0;

float HSM_2ND_SCREEN_POS_Y = 0.0;

float HSM_2ND_SCREEN_CROP_PERCENT_ZOOM = 0.0;

float HSM_2ND_SCREEN_CROP_PERCENT_TOP = 0.0;

float HSM_2ND_SCREEN_CROP_PERCENT_BOTTOM = 0.0;

float HSM_2ND_SCREEN_CROP_PERCENT_LEFT = 0.0;

float HSM_2ND_SCREEN_CROP_PERCENT_RIGHT = 0.0;

float HSM_SCREEN_REFLECTION_SCALE = 0.0;

float HSM_SCREEN_REFLECTION_POS_X = 0.0;

float HSM_SCREEN_REFLECTION_POS_Y = 0.0;

float HSM_AMBIENT1_HUE = 0.0;

float HSM_AMBIENT1_SATURATION = 0.0;

float HSM_AMBIENT1_VALUE = 0.0;

float HSM_AMBIENT1_CONTRAST = 0.0;

float HSM_AMBIENT1_SCALE_KEEP_ASPECT = 0.0;

float HSM_AMBIENT1_SCALE_INHERIT_MODE = 0.0;

float HSM_AMBIENT1_SCALE = 0.0;

float HSM_AMBIENT1_SCALE_X = 0.0;

float HSM_AMBIENT1_ROTATE = 0.0;

float HSM_AMBIENT1_MIRROR_HORZ = 0.0;

float HSM_AMBIENT1_POS_INHERIT_MODE = 0.0;

float HSM_AMBIENT1_POSITION_X = 0.0;

float HSM_AMBIENT1_POSITION_Y = 0.0;

float HSM_AMBIENT1_DITHERING_SAMPLES = 0.0;

float HSM_AMBIENT2_HUE = 0.0;

float HSM_AMBIENT2_SATURATION = 0.0;

float HSM_AMBIENT2_VALUE = 0.0;

float HSM_AMBIENT2_CONTRAST = 0.0;

float HSM_AMBIENT2_SCALE_KEEP_ASPECT = 0.0;

float HSM_AMBIENT2_SCALE_INHERIT_MODE = 0.0;

float HSM_AMBIENT2_SCALE = 0.0;

float HSM_AMBIENT2_SCALE_X = 0.0;

float HSM_AMBIENT2_ROTATE = 0.0;

float HSM_AMBIENT2_MIRROR_HORZ = 0.0;

float HSM_AMBIENT2_POS_INHERIT_MODE = 0.0;

float HSM_AMBIENT2_POSITION_X = 0.0;

float HSM_AMBIENT2_POSITION_Y = 0.0;

float HSM_BZL_OPACITY = 0.0;

float HSM_BZL_BLEND_MODE = 0.0;

float HSM_BZL_WIDTH = 0.0;

float HSM_BZL_HEIGHT = 0.0;

float HSM_BZL_INNER_CORNER_RADIUS_SCALE = 0.0;

float SOURCE_MATTE_PREMULTIPLIED = 0.0;

float SOURCE_MATTE_WHITE = 0.0;

float SOURCE_MATTE_NONE = 0.0;

float BLEND_MODE_OFF = 0.0;

float BLEND_MODE_NORMAL = 0.0;

float BLEND_MODE_ADD = 0.0;

float BLEND_MODE_MULTIPLY = 0.0;

float CURVATURE_MODE_OFF = 0.0;

float CURVATURE_MODE_2D = 0.0;

float CURVATURE_MODE_2D_CYLINDER = 0.0;

float CURVATURE_MODE_3D_1_ = 0.0;

float CURVATURE_MODE_3D_2_ = 0.0;

float CURVATURE_MODE_3D_CYLINDER = 0.0;

layout(std140) uniform Push_block_1Fragment { Push _group_0_binding_5_fs; };

uniform highp sampler2D _group_0_binding_2_fs;

vec2 vTexCoord_1 = vec2(0.0);

vec4 FragColor = vec4(0.0);

smooth in vec2 _vs2fs_location0;
layout(location = 0) out vec4 _fs2p_location0;

float moncurve_r_u0028_f1_u003b_f1_u003b_f1_u003b(inout float color, inout float gamma, inout float offs) {
    float yb = 0.0;
    float rs = 0.0;
    float local = 0.0;
    float _e866 = color;
    color = clamp(_e866, 0.0, 1.0);
    float _e868 = offs;
    float _e869 = gamma;
    float _e871 = gamma;
    float _e873 = offs;
    float _e877 = gamma;
    yb = pow(((_e868 * _e869) / ((_e871 - 1.0) * (1.0 + _e873))), _e877);
    float _e879 = gamma;
    float _e881 = offs;
    float _e883 = gamma;
    float _e886 = offs;
    float _e888 = gamma;
    float _e890 = gamma;
    rs = (pow(((_e879 - 1.0) / _e881), (_e883 - 1.0)) * pow(((1.0 + _e886) / _e888), _e890));
    float _e893 = color;
    float _e894 = yb;
    if ((_e893 > _e894)) {
        float _e896 = offs;
        float _e898 = color;
        float _e899 = gamma;
        float _e903 = offs;
        local = (((1.0 + _e896) * pow(_e898, (1.0 / _e899))) - _e903);
    } else {
        float _e905 = color;
        float _e906 = rs;
        local = (_e905 * _e906);
    }
    float _e908 = local;
    color = _e908;
    float _e909 = color;
    return _e909;
}

vec3 moncurve_r_f3_u0028_vf3_u003b_f1_u003b_f1_u003b(inout vec3 color_1, inout float gamma_1, inout float offs_1) {
    float param = 0.0;
    float param_1 = 0.0;
    float param_2 = 0.0;
    float param_3 = 0.0;
    float param_4 = 0.0;
    float param_5 = 0.0;
    float param_6 = 0.0;
    float param_7 = 0.0;
    float param_8 = 0.0;
    float _e873 = color_1[0u];
    param = _e873;
    float _e874 = gamma_1;
    param_1 = _e874;
    float _e875 = offs_1;
    param_2 = _e875;
    float _e876 = moncurve_r_u0028_f1_u003b_f1_u003b_f1_u003b(param, param_1, param_2);
    color_1[0u] = _e876;
    float _e879 = color_1[1u];
    param_3 = _e879;
    float _e880 = gamma_1;
    param_4 = _e880;
    float _e881 = offs_1;
    param_5 = _e881;
    float _e882 = moncurve_r_u0028_f1_u003b_f1_u003b_f1_u003b(param_3, param_4, param_5);
    color_1[1u] = _e882;
    float _e885 = color_1[2u];
    param_6 = _e885;
    float _e886 = gamma_1;
    param_7 = _e886;
    float _e887 = offs_1;
    param_8 = _e887;
    float _e888 = moncurve_r_u0028_f1_u003b_f1_u003b_f1_u003b(param_6, param_7, param_8);
    color_1[2u] = _e888;
    vec3 _e890 = color_1;
    return _e890;
}

float rolled_gain_u0028_f1_u003b_f1_u003b(inout float color_2, inout float gain) {
    float gx = 0.0;
    float anch = 0.0;
    float local_1 = 0.0;
    float local_2 = 0.0;
    float _e866 = gain;
    gx = (abs(_e866) + 0.001);
    float _e869 = gain;
    if ((_e869 > 0.0)) {
        float _e871 = gx;
        local_1 = (0.5 / (_e871 / 2.0));
    } else {
        float _e874 = gx;
        local_1 = (0.5 / _e874);
    }
    float _e876 = local_1;
    anch = _e876;
    float _e877 = gain;
    if ((_e877 > 0.0)) {
        float _e879 = color_2;
        float _e880 = color_2;
        float _e881 = anch;
        float _e883 = anch;
        local_2 = (_e879 * ((_e880 - _e881) / (1.0 - _e883)));
    } else {
        float _e887 = color_2;
        float _e888 = anch;
        float _e890 = color_2;
        float _e891 = anch;
        float _e895 = gain;
        local_2 = ((_e887 * ((1.0 - _e888) / (_e890 - _e891))) * (1.0 - _e895));
    }
    float _e898 = local_2;
    color_2 = _e898;
    float _e899 = color_2;
    return _e899;
}

vec3 rolled_gain_v3_u0028_vf3_u003b_f1_u003b(inout vec3 color_3, inout float gain_1) {
    float param_9 = 0.0;
    float param_10 = 0.0;
    float param_11 = 0.0;
    float param_12 = 0.0;
    float param_13 = 0.0;
    float param_14 = 0.0;
    float _e869 = color_3[0u];
    param_9 = _e869;
    float _e870 = gain_1;
    param_10 = _e870;
    float _e871 = rolled_gain_u0028_f1_u003b_f1_u003b(param_9, param_10);
    color_3[0u] = _e871;
    float _e874 = color_3[1u];
    param_11 = _e874;
    float _e875 = gain_1;
    param_12 = _e875;
    float _e876 = rolled_gain_u0028_f1_u003b_f1_u003b(param_11, param_12);
    color_3[1u] = _e876;
    float _e879 = color_3[2u];
    param_13 = _e879;
    float _e880 = gain_1;
    param_14 = _e880;
    float _e881 = rolled_gain_u0028_f1_u003b_f1_u003b(param_13, param_14);
    color_3[2u] = _e881;
    vec3 _e883 = color_3;
    return _e883;
}

mat3x3 RGB_to_XYZ_mat_u0028_mf33_u003b(inout mat3x3 primaries) {
    vec3 T = vec3(0.0);
    mat3x3 TB = mat3x3(0.0);
    mat3x3 _e863 = primaries;
    T = (vec3(0.9504574, 1.0, 1.089436) * inverse(_e863));
    float _e867 = T[0u];
    float _e869 = T[1u];
    float _e871 = T[2u];
    TB = mat3x3(vec3(_e867, 0.0, 0.0), vec3(0.0, _e869, 0.0), vec3(0.0, 0.0, _e871));
    mat3x3 _e876 = TB;
    mat3x3 _e877 = primaries;
    return (_e876 * _e877);
}

vec3 XYZ_to_RGB_u0028_vf3_u003b_mf33_u003b(inout vec3 XYZ, inout mat3x3 primaries_1) {
    mat3x3 param_15 = mat3x3(0.0);
    vec3 _e863 = XYZ;
    mat3x3 _e864 = primaries_1;
    param_15 = _e864;
    mat3x3 _e865 = RGB_to_XYZ_mat_u0028_mf33_u003b(param_15);
    return (_e863 * inverse(_e865));
}

vec3 YxytoXYZ_u0028_vf3_u003b(inout vec3 Yxy) {
    float Xs = 0.0;
    float Xsz = 0.0;
    vec3 XYZ_1 = vec3(0.0);
    float _e865 = Yxy[0u];
    float _e867 = Yxy[1u];
    float _e869 = Yxy[2u];
    Xs = (_e865 * (_e867 / _e869));
    float _e873 = Yxy[0u];
    Xsz = ((_e873 <= 0.0) ? 0.0 : 1.0);
    float _e876 = Xsz;
    float _e878 = Xs;
    float _e880 = Yxy[0u];
    float _e881 = Xs;
    float _e883 = Yxy[1u];
    float _e885 = Xs;
    float _e888 = Yxy[0u];
    XYZ_1 = (vec3(_e876) * vec3(_e878, _e880, (((_e881 / _e883) - _e885) - _e888)));
    vec3 _e892 = XYZ_1;
    return _e892;
}

float moncurve_f_u0028_f1_u003b_f1_u003b_f1_u003b(inout float color_4, inout float gamma_2, inout float offs_2) {
    float fs = 0.0;
    float xb = 0.0;
    float local_3 = 0.0;
    float _e866 = color_4;
    color_4 = clamp(_e866, 0.0, 1.0);
    float _e868 = gamma_2;
    float _e870 = offs_2;
    float _e872 = offs_2;
    float _e873 = gamma_2;
    float _e875 = gamma_2;
    float _e877 = offs_2;
    float _e881 = gamma_2;
    fs = (((_e868 - 1.0) / _e870) * pow(((_e872 * _e873) / ((_e875 - 1.0) * (1.0 + _e877))), _e881));
    float _e884 = offs_2;
    float _e885 = gamma_2;
    xb = (_e884 / (_e885 - 1.0));
    float _e888 = color_4;
    float _e889 = xb;
    if ((_e888 > _e889)) {
        float _e891 = color_4;
        float _e892 = offs_2;
        float _e894 = offs_2;
        float _e897 = gamma_2;
        local_3 = pow(((_e891 + _e892) / (1.0 + _e894)), _e897);
    } else {
        float _e899 = color_4;
        float _e900 = fs;
        local_3 = (_e899 * _e900);
    }
    float _e902 = local_3;
    color_4 = _e902;
    float _e903 = color_4;
    return _e903;
}

float contrast_sigmoid_u0028_f1_u003b_f1_u003b_f1_u003b(inout float color_5, inout float cont, inout float pivot) {
    float knee = 0.0;
    float shldr = 0.0;
    float _e865 = cont;
    cont = pow((_e865 + 1.0), 3.0);
    float _e868 = cont;
    float _e869 = pivot;
    knee = (1.0 / (1.0 + exp((_e868 * _e869))));
    float _e874 = cont;
    float _e875 = pivot;
    shldr = (1.0 / (1.0 + exp((_e874 * (_e875 - 1.0)))));
    float _e881 = cont;
    float _e882 = pivot;
    float _e883 = color_5;
    float _e889 = knee;
    float _e891 = shldr;
    float _e892 = knee;
    color_5 = (((1.0 / (1.0 + exp((_e881 * (_e882 - _e883))))) - _e889) / (_e891 - _e892));
    float _e895 = color_5;
    return _e895;
}

vec3 XYZtoYxy_u0028_vf3_u003b(inout vec3 XYZ_2) {
    float XYZrgb = 0.0;
    float Yxyg = 0.0;
    float local_4 = 0.0;
    float Yxyb = 0.0;
    float local_5 = 0.0;
    float _e867 = XYZ_2[0u];
    float _e869 = XYZ_2[1u];
    float _e872 = XYZ_2[2u];
    XYZrgb = ((_e867 + _e869) + _e872);
    float _e874 = XYZrgb;
    if ((_e874 <= 0.0)) {
        local_4 = 0.3805;
    } else {
        float _e877 = XYZ_2[0u];
        float _e878 = XYZrgb;
        local_4 = (_e877 / _e878);
    }
    float _e880 = local_4;
    Yxyg = _e880;
    float _e881 = XYZrgb;
    if ((_e881 <= 0.0)) {
        local_5 = 0.3769;
    } else {
        float _e884 = XYZ_2[1u];
        float _e885 = XYZrgb;
        local_5 = (_e884 / _e885);
    }
    float _e887 = local_5;
    Yxyb = _e887;
    float _e889 = XYZ_2[1u];
    float _e890 = Yxyg;
    float _e891 = Yxyb;
    return vec3(_e889, _e890, _e891);
}

vec3 GamutCompression_u0028_vf3_u003b_f1_u003b(inout vec3 rgb, inout float grey) {
    vec3 beam = vec3(0.0);
    vec3 sat = vec3(0.0);
    float temp = 0.0;
    vec3 WPD = vec3(0.0);
    vec3 local_6 = vec3(0.0);
    mat2x3 LimThres = mat2x3(0.0);
    mat2x3 local_7 = mat2x3(0.0);
    mat2x3 local_8 = mat2x3(0.0);
    mat2x3 local_9 = mat2x3(0.0);
    mat2x3 local_10 = mat2x3(0.0);
    mat2x3 local_11 = mat2x3(0.0);
    mat2x3 local_12 = mat2x3(0.0);
    mat2x3 local_13 = mat2x3(0.0);
    mat2x3 local_14 = mat2x3(0.0);
    mat2x3 local_15 = mat2x3(0.0);
    mat2x3 local_16 = mat2x3(0.0);
    mat2x3 local_17 = mat2x3(0.0);
    mat2x3 local_18 = mat2x3(0.0);
    vec3 th = vec3(0.0);
    vec3 dl = vec3(0.0);
    vec3 s = vec3(0.0);
    float ac = 0.0;
    vec3 d = vec3(0.0);
    vec3 local_19 = vec3(0.0);
    vec3 sf = vec3(0.0);
    vec3 cd = vec3(0.0);
    float local_20 = 0.0;
    float local_21 = 0.0;
    float local_22 = 0.0;
    float _e892 = _group_0_binding_0_fs.g_CRT_bg;
    float _e894 = _group_0_binding_0_fs.g_CRT_bb;
    float _e896 = _group_0_binding_0_fs.g_CRT_br;
    float _e900 = _group_0_binding_0_fs.g_CRT_br;
    float _e902 = _group_0_binding_0_fs.g_CRT_bg;
    beam = max(vec3(0.0, 0.0, 0.0), vec3(_e892, ((_e894 + _e896) / 2.0), ((_e900 + _e902) / 2.0)));
    float _e908 = _group_0_binding_0_fs.g_satg;
    float _e910 = _group_0_binding_0_fs.g_satb;
    float _e912 = _group_0_binding_0_fs.g_satr;
    float _e916 = _group_0_binding_0_fs.g_satr;
    float _e918 = _group_0_binding_0_fs.g_satg;
    sat = max(vec3(0.0, 0.0, 0.0), (vec3(_e908, ((_e910 + _e912) / 2.0), ((_e916 + _e918) / 2.0)) + vec3(1.0)));
    float _e926 = _group_0_binding_0_fs.wp_temperature;
    temp = ((max(0.0, (abs((_e926 - 7000.0)) - 1000.0)) / 825.0) + 1.0);
    float _e934 = _group_0_binding_0_fs.wp_temperature;
    if ((_e934 < 7000.0)) {
        float _e936 = temp;
        float _e937 = temp;
        local_6 = vec3(1.0, _e936, (((_e937 - 1.0) / 2.0) + 1.0));
    } else {
        float _e942 = temp;
        float _e946 = temp;
        local_6 = vec3((((_e942 - 1.0) / 2.0) + 1.0), _e946, 1.0);
    }
    vec3 _e948 = local_6;
    WPD = _e948;
    float _e950 = _group_0_binding_5_fs.g_sat;
    vec3 _e953 = sat;
    vec3 _e954 = beam;
    vec3 _e957 = WPD;
    sat = (((_e953 * _e954) * max(0.0, (_e950 + 1.0))) * _e957);
    LimThres = mat2x3(vec3(0.1, 0.1, 0.1), vec3(0.125, 0.125, 0.125));
    float _e960 = _group_0_binding_5_fs.g_space_out;
    if ((_e960 < 1.0)) {
        float _e963 = _group_0_binding_5_fs.g_crtgamut;
        if ((_e963 == 3.0)) {
            local_7 = mat2x3(vec3(0.0, 0.044065, 0.0), vec3(0.0, 0.095638, 0.0));
        } else {
            float _e966 = _group_0_binding_5_fs.g_crtgamut;
            if ((_e966 == 2.0)) {
                local_8 = mat2x3(vec3(0.00691, 0.092133, 0.0), vec3(0.039836, 0.12139, 0.0));
            } else {
                float _e969 = _group_0_binding_5_fs.g_crtgamut;
                if ((_e969 == 1.0)) {
                    local_9 = mat2x3(vec3(0.018083, 0.059489, 0.017911), vec3(0.06657, 0.105996, 0.066276));
                } else {
                    float _e972 = _group_0_binding_5_fs.g_crtgamut;
                    if ((_e972 == -1.0)) {
                        local_10 = mat2x3(vec3(0.014947, 0.098571, 0.017911), vec3(0.060803, 0.123793, 0.066276));
                    } else {
                        float _e975 = _group_0_binding_5_fs.g_crtgamut;
                        if ((_e975 == -2.0)) {
                            local_11 = mat2x3(vec3(0.004073, 0.030307, 0.012697), vec3(0.028222, 0.083075, 0.056029));
                        } else {
                            float _e978 = _group_0_binding_5_fs.g_crtgamut;
                            if ((_e978 == -3.0)) {
                                local_12 = mat2x3(vec3(0.018424, 0.053469, 0.016841), vec3(0.067146, 0.102294, 0.064393));
                            } else {
                                mat2x3 _e980 = LimThres;
                                local_12 = _e980;
                            }
                            mat2x3 _e981 = local_12;
                            local_11 = _e981;
                        }
                        mat2x3 _e982 = local_11;
                        local_10 = _e982;
                    }
                    mat2x3 _e983 = local_10;
                    local_9 = _e983;
                }
                mat2x3 _e984 = local_9;
                local_8 = _e984;
            }
            mat2x3 _e985 = local_8;
            local_7 = _e985;
        }
        mat2x3 _e986 = local_7;
        LimThres = _e986;
    } else {
        float _e988 = _group_0_binding_5_fs.g_space_out;
        if ((_e988 == 1.0)) {
            float _e991 = _group_0_binding_5_fs.g_crtgamut;
            if ((_e991 == 3.0)) {
                local_13 = mat2x3(vec3(0.0, 0.234229, 0.00768), vec3(0.0, 0.154983, 0.042446));
            } else {
                float _e994 = _group_0_binding_5_fs.g_crtgamut;
                if ((_e994 == 2.0)) {
                    local_14 = mat2x3(vec3(0.078526, 0.108432, 0.006143), vec3(0.115731, 0.127194, 0.037039));
                } else {
                    float _e997 = _group_0_binding_5_fs.g_crtgamut;
                    if ((_e997 == 1.0)) {
                        local_15 = mat2x3(vec3(0.021531, 0.237184, 0.013466), vec3(0.072018, 0.155438, 0.057731));
                    } else {
                        float _e1000 = _group_0_binding_5_fs.g_crtgamut;
                        if ((_e1000 == -1.0)) {
                            local_16 = mat2x3(vec3(0.05164, 0.103332, 0.01355), vec3(0.101092, 0.125474, 0.057912));
                        } else {
                            float _e1003 = _group_0_binding_5_fs.g_crtgamut;
                            if ((_e1003 == -2.0)) {
                                local_17 = mat2x3(vec3(0.032717, 0.525361, 0.023928), vec3(0.085609, 0.184491, 0.075381));
                            } else {
                                float _e1006 = _group_0_binding_5_fs.g_crtgamut;
                                if ((_e1006 == -3.0)) {
                                    local_18 = mat2x3(vec3(0.0, 0.377522, 0.043076), vec3(0.0, 0.17239, 0.094873));
                                } else {
                                    mat2x3 _e1008 = LimThres;
                                    local_18 = _e1008;
                                }
                                mat2x3 _e1009 = local_18;
                                local_17 = _e1009;
                            }
                            mat2x3 _e1010 = local_17;
                            local_16 = _e1010;
                        }
                        mat2x3 _e1011 = local_16;
                        local_15 = _e1011;
                    }
                    mat2x3 _e1012 = local_15;
                    local_14 = _e1012;
                }
                mat2x3 _e1013 = local_14;
                local_13 = _e1013;
            }
            mat2x3 _e1014 = local_13;
            LimThres = _e1014;
        }
    }
    vec3 _e1016 = LimThres[1];
    vec3 _e1017 = sat;
    th = (vec3(1.0) - (_e1016 * ((_e1017 * 0.4) + vec3(0.3))));
    vec3 _e1025 = LimThres[0];
    vec3 _e1026 = sat;
    dl = (vec3(1.0) + (_e1025 * _e1026));
    vec3 _e1030 = th;
    vec3 _e1032 = dl;
    s = ((vec3(1.0, 1.0, 1.0) - _e1030) / sqrt((max(vec3(1.001, 1.001, 1.001), _e1032) - vec3(1.0))));
    float _e1039 = rgb[0u];
    float _e1041 = rgb[1u];
    float _e1043 = rgb[2u];
    ac = max(_e1039, max(_e1041, _e1043));
    float _e1046 = ac;
    if ((_e1046 == 0.0)) {
        local_19 = vec3(0.0, 0.0, 0.0);
    } else {
        float _e1048 = ac;
        vec3 _e1049 = rgb;
        float _e1052 = ac;
        local_19 = ((vec3(_e1048) - _e1049) / vec3(abs(_e1052)));
    }
    vec3 _e1056 = local_19;
    d = _e1056;
    vec3 _e1057 = s;
    vec3 _e1058 = d;
    vec3 _e1059 = th;
    vec3 _e1061 = s;
    vec3 _e1062 = s;
    vec3 _e1069 = s;
    vec3 _e1070 = s;
    vec3 _e1071 = s;
    vec3 _e1078 = th;
    sf = (((_e1057 * sqrt(((_e1058 - _e1059) + ((_e1061 * _e1062) / vec3(4.0))))) - (_e1069 * sqrt(((_e1070 * _e1071) / vec3(4.0))))) + _e1078);
    float _e1081 = d[0u];
    float _e1083 = th[0u];
    if ((_e1081 < _e1083)) {
        float _e1086 = d[0u];
        local_20 = _e1086;
    } else {
        float _e1088 = sf[0u];
        local_20 = _e1088;
    }
    float _e1089 = local_20;
    cd[0u] = _e1089;
    float _e1092 = d[1u];
    float _e1094 = th[1u];
    if ((_e1092 < _e1094)) {
        float _e1097 = d[1u];
        local_21 = _e1097;
    } else {
        float _e1099 = sf[1u];
        local_21 = _e1099;
    }
    float _e1100 = local_21;
    cd[1u] = _e1100;
    float _e1103 = d[2u];
    float _e1105 = th[2u];
    if ((_e1103 < _e1105)) {
        float _e1108 = d[2u];
        local_22 = _e1108;
    } else {
        float _e1110 = sf[2u];
        local_22 = _e1110;
    }
    float _e1111 = local_22;
    cd[2u] = _e1111;
    vec3 _e1113 = rgb;
    float _e1114 = ac;
    vec3 _e1115 = cd;
    float _e1116 = ac;
    float _e1121 = grey;
    float _e1123 = _group_0_binding_5_fs.g_CRT_l;
    return mix(_e1113, (vec3(_e1114) - (_e1115 * abs(_e1116))), vec3(pow(_e1121, (1.0 / _e1123))));
}

float SatMask_u0028_f1_u003b_f1_u003b_f1_u003b(inout float color_r, inout float color_g, inout float color_b) {
    float max_rgb = 0.0;
    float min_rgb = 0.0;
    float msk = 0.0;
    float _e866 = color_r;
    float _e867 = color_g;
    float _e868 = color_b;
    max_rgb = max(_e866, max(_e867, _e868));
    float _e871 = color_r;
    float _e872 = color_g;
    float _e873 = color_b;
    min_rgb = min(_e871, min(_e872, _e873));
    float _e876 = max_rgb;
    float _e877 = min_rgb;
    float _e879 = max_rgb;
    float _e880 = min_rgb;
    msk = clamp(((_e876 - _e877) / (_e879 + _e880)), 0.0, 1.0);
    float _e884 = msk;
    return _e884;
}

vec3 RGB_to_XYZ_u0028_vf3_u003b_mf33_u003b(inout vec3 RGB, inout mat3x3 primaries_2) {
    mat3x3 param_16 = mat3x3(0.0);
    vec3 _e863 = RGB;
    mat3x3 _e864 = primaries_2;
    param_16 = _e864;
    mat3x3 _e865 = RGB_to_XYZ_mat_u0028_mf33_u003b(param_16);
    return (_e863 * _e865);
}

vec3 wp_adjust_u0028_vf3_u003b_f1_u003b_mf33_u003b_mf33_u003b(inout vec3 RGB_1, inout float temperature, inout mat3x3 primaries_3, inout mat3x3 display) {
    float temp3_ = 0.0;
    float temp6_ = 0.0;
    float temp9_ = 0.0;
    vec3 wp = vec3(0.0);
    float local_23 = 0.0;
    float local_24 = 0.0;
    vec3 VKV = vec3(0.0);
    mat3x3 VK = mat3x3(0.0);
    mat3x3 CAM = mat3x3(0.0);
    mat3x3 mata = mat3x3(0.0);
    mat3x3 param_17 = mat3x3(0.0);
    mat3x3 matb = mat3x3(0.0);
    mat3x3 param_18 = mat3x3(0.0);
    float _e877 = temperature;
    temp3_ = (1000.0 / _e877);
    float _e879 = temperature;
    temp6_ = (1000000.0 / pow(_e879, 2.0));
    float _e882 = temperature;
    temp9_ = (1000000000.0 / pow(_e882, 3.0));
    wp = vec3(1.0, 1.0, 1.0);
    float _e885 = temperature;
    if ((_e885 < 5500.0)) {
        float _e887 = temp3_;
        float _e890 = temp6_;
        float _e893 = temp9_;
        local_23 = (((0.244058 + (0.0989971 * _e887)) + (2.96545 * _e890)) - (4.59673 * _e893));
    } else {
        float _e896 = temperature;
        if ((_e896 < 8000.0)) {
            float _e898 = temp3_;
            float _e901 = temp6_;
            float _e904 = temp9_;
            local_24 = (((0.200033 + (0.954563 * _e898)) - (2.53169 * _e901)) + (7.08578 * _e904));
        } else {
            float _e907 = temp3_;
            float _e910 = temp6_;
            float _e913 = temp9_;
            local_24 = (((0.237045 + (0.243744 * _e907)) + (1.94062 * _e910)) - (2.11004 * _e913));
        }
        float _e916 = local_24;
        local_23 = _e916;
    }
    float _e917 = local_23;
    wp[0u] = _e917;
    float _e920 = wp[0u];
    float _e924 = wp[0u];
    float _e929 = wp[0u];
    wp[1u] = (((-0.275275 + (2.87396 * _e920)) - (3.02034 * pow(_e924, 2.0))) + (0.0297408 * pow(_e929, 3.0)));
    float _e935 = wp[0u];
    float _e938 = wp[1u];
    wp[2u] = ((1.0 - _e935) - _e938);
    float _e942 = wp[0u];
    float _e944 = wp[1u];
    float _e947 = wp[2u];
    float _e949 = wp[1u];
    VKV = ((vec3((_e942 / _e944), 1.0, (_e947 / _e949)) * mat3x3(vec3(0.401288, -0.250268, -0.002079), vec3(0.650173, 1.204414, 0.048952), vec3(-0.051461, 0.045854, 0.953127))) / vec3(0.12887421, 1.8757058, 1.0353134));
    float _e955 = VKV[0u];
    float _e957 = VKV[1u];
    float _e959 = VKV[2u];
    VK = mat3x3(vec3(_e955, 0.0, 0.0), vec3(0.0, _e957, 0.0), vec3(0.0, 0.0, _e959));
    mat3x3 _e964 = VK;
    CAM = (mat3x3(vec3(0.401288, -0.250268, -0.002079), vec3(0.650173, 1.204414, 0.048952), vec3(-0.051461, 0.045854, 0.953127)) * (_e964 * inverse(mat3x3(vec3(0.401288, -0.250268, -0.002079), vec3(0.650173, 1.204414, 0.048952), vec3(-0.051461, 0.045854, 0.953127)))));
    mat3x3 _e968 = primaries_3;
    param_17 = _e968;
    mat3x3 _e969 = RGB_to_XYZ_mat_u0028_mf33_u003b(param_17);
    mata = _e969;
    mat3x3 _e970 = display;
    param_18 = _e970;
    mat3x3 _e971 = RGB_to_XYZ_mat_u0028_mf33_u003b(param_18);
    matb = _e971;
    vec3 _e972 = RGB_1;
    mat3x3 _e973 = mata;
    mat3x3 _e974 = CAM;
    mat3x3 _e976 = matb;
    return (_e972 * ((_e973 * _e974) * inverse(_e976)));
}

float EOTF_1886a_u0028_f1_u003b_f1_u003b_f1_u003b_f1_u003b(inout float color_6, inout float bl, inout float brightness, inout float contrast) {
    float b = 0.0;
    float a = 0.0;
    float local_25 = 0.0;
    float Lw = 0.0;
    float Lb = 0.0;
    float k = 0.0;
    float sl = 0.0;
    float local_26 = 0.0;
    float bc = 0.0;
    float _e873 = bl;
    b = pow(_e873, 0.41666666);
    float _e875 = b;
    a = (6.8129206 - _e875);
    float _e877 = brightness;
    float _e880 = b;
    float _e881 = a;
    b = (((_e877 - 50.0) / 250.0) + (_e880 / _e881));
    float _e884 = contrast;
    if ((_e884 != 50.0)) {
        float _e886 = contrast;
        local_25 = pow(2.0, ((_e886 - 50.0) / 50.0));
    } else {
        local_25 = 1.0;
    }
    float _e890 = local_25;
    a = _e890;
    float _e891 = a;
    Lw = (1.0 * _e891);
    float _e893 = b;
    float _e894 = a;
    Lb = min((_e893 * _e894), 0.35);
    float _e897 = Lw;
    float _e898 = Lb;
    k = (_e897 / pow((1.0 + _e898), 2.6));
    float _e902 = k;
    float _e903 = Lb;
    sl = (_e902 * pow((0.35 + _e903), -0.4));
    float _e907 = color_6;
    if ((_e907 >= 0.35)) {
        float _e909 = k;
        float _e910 = color_6;
        float _e911 = Lb;
        local_26 = (_e909 * pow((_e910 + _e911), 2.6));
    } else {
        float _e915 = sl;
        float _e916 = color_6;
        float _e917 = Lb;
        local_26 = (_e915 * pow((_e916 + _e917), 3.0));
    }
    float _e921 = local_26;
    color_6 = _e921;
    float _e922 = bl;
    bc = (0.00446395 * pow(_e922, 1.23486));
    float _e925 = color_6;
    float _e926 = bc;
    float _e929 = bc;
    color_6 = min((max((_e925 - _e926), 0.0) * (1.0 / (1.0 - _e929))), 1.0);
    float _e934 = color_6;
    float _e935 = bl;
    color_6 = pow(_e934, (1.0 - (0.00843283 * pow(_e935, 1.22744))));
    float _e940 = color_6;
    return _e940;
}

vec3 EOTF_1886a_f3_u0028_vf3_u003b_f1_u003b_f1_u003b_f1_u003b(inout vec3 color_7, inout float BlackLevel, inout float brightness_1, inout float contrast_1) {
    float param_19 = 0.0;
    float param_20 = 0.0;
    float param_21 = 0.0;
    float param_22 = 0.0;
    float param_23 = 0.0;
    float param_24 = 0.0;
    float param_25 = 0.0;
    float param_26 = 0.0;
    float param_27 = 0.0;
    float param_28 = 0.0;
    float param_29 = 0.0;
    float param_30 = 0.0;
    float _e877 = color_7[0u];
    param_19 = _e877;
    float _e878 = BlackLevel;
    param_20 = _e878;
    float _e879 = brightness_1;
    param_21 = _e879;
    float _e880 = contrast_1;
    param_22 = _e880;
    float _e881 = EOTF_1886a_u0028_f1_u003b_f1_u003b_f1_u003b_f1_u003b(param_19, param_20, param_21, param_22);
    color_7[0u] = _e881;
    float _e884 = color_7[1u];
    param_23 = _e884;
    float _e885 = BlackLevel;
    param_24 = _e885;
    float _e886 = brightness_1;
    param_25 = _e886;
    float _e887 = contrast_1;
    param_26 = _e887;
    float _e888 = EOTF_1886a_u0028_f1_u003b_f1_u003b_f1_u003b_f1_u003b(param_23, param_24, param_25, param_26);
    color_7[1u] = _e888;
    float _e891 = color_7[2u];
    param_27 = _e891;
    float _e892 = BlackLevel;
    param_28 = _e892;
    float _e893 = brightness_1;
    param_29 = _e893;
    float _e894 = contrast_1;
    param_30 = _e894;
    float _e895 = EOTF_1886a_u0028_f1_u003b_f1_u003b_f1_u003b_f1_u003b(param_27, param_28, param_29, param_30);
    color_7[2u] = _e895;
    vec3 _e897 = color_7;
    return _e897;
}

vec3 YUV_r601_u0028_vf3_u003b_f1_u003b(inout vec3 YUV, inout float NTSC_U) {
    float _e863 = YUV[0u];
    float _e864 = NTSC_U;
    float _e868 = NTSC_U;
    YUV[0u] = ((_e863 - ((_e864 == 1.0) ? 0.0627451 : 0.0)) * (255.0 / ((_e868 == 1.0) ? 219.0 : 235.0)));
    vec3 _e874 = YUV;
    return (_e874 * mat3x3(vec3(1.0, -2.9378826e-8, 1.1383928), vec3(1.0, -0.39655256, -0.5800844), vec3(1.0, 2.0318725, 0.0)));
}

float Quantize8_u0028_f1_u003b(inout float col) {
    float _e861 = col;
    col = min(255.0, floor(((_e861 * 255.0) + 0.5)));
    float _e866 = col;
    return _e866;
}

vec3 Quantize8_f3_u0028_vf3_u003b(inout vec3 col_1) {
    float param_31 = 0.0;
    float param_32 = 0.0;
    float param_33 = 0.0;
    float _e865 = col_1[0u];
    param_31 = _e865;
    float _e866 = Quantize8_u0028_f1_u003b(param_31);
    col_1[0u] = _e866;
    float _e869 = col_1[1u];
    param_32 = _e869;
    float _e870 = Quantize8_u0028_f1_u003b(param_32);
    col_1[1u] = _e870;
    float _e873 = col_1[2u];
    param_33 = _e873;
    float _e874 = Quantize8_u0028_f1_u003b(param_33);
    col_1[2u] = _e874;
    vec3 _e876 = col_1;
    return _e876;
}

vec3 r601_YUV_u0028_vf3_u003b_f1_u003b(inout vec3 RGB_2, inout float NTSC_U_1) {
    mat3x3 conv_mat = mat3x3(0.0);
    vec3 YUV_1 = vec3(0.0);
    float local_27 = 0.0;
    conv_mat = mat3x3(vec3(0.298912, 0.586603, 0.114485), vec3(-0.1471116, -0.2887007, 0.4358123), vec3(0.6158577, -0.5152905, -0.100567214));
    vec3 _e865 = RGB_2;
    mat3x3 _e866 = conv_mat;
    YUV_1 = (_e865 * _e866);
    float _e868 = NTSC_U_1;
    if ((_e868 == 1.0)) {
        float _e871 = YUV_1[0u];
        local_27 = ((_e871 * 219.0) + 16.0);
    } else {
        float _e875 = YUV_1[0u];
        local_27 = (_e875 * 235.0);
    }
    float _e877 = local_27;
    YUV_1[0u] = _e877;
    float _e880 = YUV_1[0u];
    vec3 _e882 = YUV_1;
    vec2 _e883 = _e882.yz;
    return vec3((_e880 / 255.0), _e883.x, _e883.y);
}

float contrast_sigmoid_inv_u0028_f1_u003b_f1_u003b_f1_u003b(inout float color_8, inout float cont_1, inout float pivot_1) {
    float knee_1 = 0.0;
    float shldr_1 = 0.0;
    float _e865 = cont_1;
    cont_1 = pow((_e865 - 1.0), 3.0);
    float _e868 = cont_1;
    float _e869 = pivot_1;
    knee_1 = (1.0 / (1.0 + exp((_e868 * _e869))));
    float _e874 = cont_1;
    float _e875 = pivot_1;
    shldr_1 = (1.0 / (1.0 + exp((_e874 * (_e875 - 1.0)))));
    float _e881 = pivot_1;
    float _e882 = color_8;
    float _e883 = shldr_1;
    float _e884 = knee_1;
    float _e887 = knee_1;
    float _e892 = cont_1;
    color_8 = (_e881 - (log(((1.0 / ((_e882 * (_e883 - _e884)) + _e887)) - 1.0)) / _e892));
    float _e895 = color_8;
    return _e895;
}

void main_1() {
    float local_28 = 0.0;
    float lum_exp = 0.0;
    vec4 src_rgba = vec4(0.0);
    vec3 src = vec3(0.0);
    vec3 local_29 = vec3(0.0);
    vec3 local_30 = vec3(0.0);
    float param_34 = 0.0;
    float param_35 = 0.0;
    float param_36 = 0.0;
    float param_37 = 0.0;
    float param_38 = 0.0;
    float param_39 = 0.0;
    float param_40 = 0.0;
    float param_41 = 0.0;
    float param_42 = 0.0;
    bool NTSC_U_2 = false;
    vec2 UVmax = vec2(0.0);
    float param_43 = 0.0;
    float param_44 = 0.0;
    vec2 Ymax = vec2(0.0);
    vec3 col_2 = vec3(0.0);
    vec3 param_45 = vec3(0.0);
    float param_46 = 0.0;
    vec3 param_47 = vec3(0.0);
    float hue_radians = 0.0;
    float hue = 0.0;
    float local_31 = 0.0;
    float chroma = 0.0;
    vec3 local_32 = vec3(0.0);
    vec3 param_48 = vec3(0.0);
    float param_49 = 0.0;
    vec3 param_50 = vec3(0.0);
    vec3 param_51 = vec3(0.0);
    float param_52 = 0.0;
    float param_53 = 0.0;
    float param_54 = 0.0;
    vec4 screen = vec4(0.0);
    mat4x4 color_9 = mat4x4(0.0);
    mat3x3 m_in = mat3x3(0.0);
    mat3x3 m_ou = mat3x3(0.0);
    vec3 local_33 = vec3(0.0);
    vec3 param_55 = vec3(0.0);
    float param_56 = 0.0;
    mat3x3 param_57 = mat3x3(0.0);
    mat3x3 param_58 = mat3x3(0.0);
    vec3 coeff = vec3(0.0);
    mat3x3 param_59 = mat3x3(0.0);
    vec3 src_h = vec3(0.0);
    vec3 param_60 = vec3(0.0);
    mat3x3 param_61 = mat3x3(0.0);
    float local_34 = 0.0;
    float local_35 = 0.0;
    float local_36 = 0.0;
    float hue_at = 0.0;
    float hue_radians_r = 0.0;
    float hue_r = 0.0;
    float hue_radians_g = 0.0;
    float hue_g = 0.0;
    float hue_radians_b = 0.0;
    float hue_b = 0.0;
    float msk_1 = 0.0;
    float sat_msk = 0.0;
    float local_37 = 0.0;
    float param_62 = 0.0;
    float param_63 = 0.0;
    float param_64 = 0.0;
    float param_65 = 0.0;
    float param_66 = 0.0;
    float param_67 = 0.0;
    float sat_1 = 0.0;
    float msat = 0.0;
    float msatx = 0.0;
    float msaty = 0.0;
    float msatz = 0.0;
    mat3x3 adjust = mat3x3(0.0);
    mat3x3 param_68 = mat3x3(0.0);
    vec3 local_38 = vec3(0.0);
    vec3 param_69 = vec3(0.0);
    float param_70 = 0.0;
    vec3 Yxy_1 = vec3(0.0);
    vec3 param_71 = vec3(0.0);
    mat3x3 param_72 = mat3x3(0.0);
    vec3 param_73 = vec3(0.0);
    float toGamma = 0.0;
    float param_74 = 0.0;
    float param_75 = 0.0;
    float param_76 = 0.0;
    float local_39 = 0.0;
    float param_77 = 0.0;
    float param_78 = 0.0;
    float param_79 = 0.0;
    float sigmoid = 0.0;
    float local_40 = 0.0;
    float param_80 = 0.0;
    float param_81 = 0.0;
    float param_82 = 0.0;
    float param_83 = 0.0;
    float param_84 = 0.0;
    float param_85 = 0.0;
    vec3 contrast_2 = vec3(0.0);
    float param_86 = 0.0;
    float param_87 = 0.0;
    float param_88 = 0.0;
    vec3 XYZsrgb = vec3(0.0);
    vec3 param_89 = vec3(0.0);
    vec3 param_90 = vec3(0.0);
    mat3x3 param_91 = mat3x3(0.0);
    vec3 param_92 = vec3(0.0);
    float param_93 = 0.0;
    float post_compensation_multiplier = 0.0;
    float adjusted_lift = 0.0;
    float local_41 = 0.0;
    float param_94 = 0.0;
    float param_95 = 0.0;
    float param_96 = 0.0;
    float DtD = 0.0;
    vec3 TRC = vec3(0.0);
    vec3 local_42 = vec3(0.0);
    vec3 local_43 = vec3(0.0);
    vec3 param_97 = vec3(0.0);
    float param_98 = 0.0;
    float param_99 = 0.0;
    vec3 Flare = vec3(0.0);
    vec3 local_44 = vec3(0.0);
    bool phi_2465_ = false;
    bool phi_2799_ = false;
    bool phi_2806_ = false;
    FOLLOW_MODE_SCALE_AND_POS = 0.0;
    FOLLOW_MODE_EXACT = 1.0;
    NEGATIVE_CROP_EXPAND_MULTIPLIER = 0.5;
    MAX_NEGATIVE_CROP = 0.5;
    DEFAULT_SCREEN_ASPECT = 1.3329918;
    DEFAULT_BEZEL_ASPECT = 1.3227223;
    DEFAULT_SCREEN_SCALE = vec2(0.0, 0.0);
    DEFAULT_BEZEL_SCALE = vec2(0.0, 0.0);
    INFOCACHE_MAX_INDEX = 4;
    CACHE_INFO_CHANGED = false;
    CURRENT_FRAME_FROM_CACHE_INFO = 0.0;
    TUBE_DIFFUSE_MASK = 0.0;
    TUBE_MASK = 0.0;
    BEZEL_MASK = 0.0;
    INSIDE_BEZEL_MASK = 0.0;
    OUTSIDE_TUBE_MASK_FOR_IMAGE = 0.0;
    FRAME_MASK = 0.0;
    FRAME_MASK_FOR_IMAGE = 0.0;
    OUTSIDE_BEZEL_MASK = 0.0;
    OUTSIDE_FRAME_MASK_FOR_IMAGE = 0.0;
    OUTSIDE_FRAME_MASK = 0.0;
    CUTOUT_MASK = 0.0;
    SCREEN_INDEX = 1.0;
    SCREEN_ASPECT = 1.0;
    SCREEN_SCALE = vec2(1.0, 1.0);
    SCREEN_SCALE_WITH_ZOOM = vec2(1.0, 1.0);
    SCREEN_POS_OFFSET = vec2(0.15, 0.15);
    SCREEN_SCALE_2ND_SCREEN = vec2(1.0, 1.0);
    SCREEN_POS_OFFSET_1ST_SCREEN = vec2(0.15, 0.15);
    SCREEN_POS_OFFSET_2ND_SCREEN = vec2(0.15, 0.15);
    VIEWPORT_SCALE = vec2(1.0, 1.0);
    VIEWPORT_POS = vec2(1.0, 1.0);
    TUBE_SCALE = vec2(1.0, 1.0);
    TUBE_DIFFUSE_SCALE = vec2(1.0, 1.0);
    TUBE_DIFFUSE_ASPECT = 1.0;
    TUBE_DIFFUSE_SCALE_1ST_SCREEN = vec2(1.0, 1.0);
    TUBE_DIFFUSE_SCALE_2ND_SCREEN = vec2(1.0, 1.0);
    FRAME_SCALE = vec2(1.0, 1.0);
    BEZEL_OUTSIDE_SCALE = vec2(0.5, 0.5);
    BACKGROUND_SCALE = vec2(0.5, 0.5);
    LED_SCALE = vec2(0.5, 0.5);
    DEVICE_SCALE = vec2(0.5, 0.5);
    DEVICELED_SCALE = vec2(0.5, 0.5);
    DECAL_SCALE = vec2(0.5, 0.5);
    CAB_GLASS_SCALE = vec2(0.5, 0.5);
    TOP_IMAGE_SCALE = vec2(0.5, 0.5);
    AVERAGE_LUMA = 0.0;
    USE_VERTICAL_SCANLINES = 0.0;
    SAMPLING_SCANLINE_DIR_MULT = 0.0;
    SAMPLING_OPPOSITE_DIR_MULT = 0.0;
    CORE_SIZE = vec2(1.0, 1.0);
    ROTATED_CORE_ORIGINAL_SIZE = vec2(1.0, 1.0);
    ROTATED_CORE_PREPPED_SIZE = vec2(1.0, 1.0);
    ROTATED_DEREZED_SIZE = vec2(1.0, 1.0);
    CROPPED_UNROTATED_SIZE = vec2(1.0, 1.0);
    CROPPED_UNROTATED_SIZE_WITH_RES_MULT = vec2(1.0, 1.0);
    CROPPED_ROTATED_SIZE = vec2(1.0, 1.0);
    CROPPED_ROTATED_SIZE_WITH_RES_MULT = vec2(1.0, 1.0);
    CROPPED_ROTATED_SIZE_WITH_RES_MULT_FEEDBACK = vec2(1.0, 1.0);
    SAMPLE_AREA_START_PIXEL_COORD = vec2(1.0, 1.0);
    SCREEN_SIZE = vec2(1.0, 1.0);
    VIEWPORT_UNSCALED_COORD = vec2(0.5, 0.5);
    SCREEN_COORD = vec2(0.5, 0.5);
    TUBE_COORD = vec2(0.5, 0.5);
    TUBE_DIFFUSE_COORD = vec2(0.5, 0.5);
    TUBE_DIFFUSE_COORD_MIXED_POS = vec2(0.5, 0.5);
    BEZEL_OUTSIDE_COORD = vec2(0.5, 0.5);
    BACKGROUND_COORD = vec2(0.5, 0.5);
    DEVICE_COORD = vec2(0.5, 0.5);
    DEVICELED_COORD = vec2(0.5, 0.5);
    LED_COORD = vec2(0.5, 0.5);
    DECAL_COORD = vec2(0.5, 0.5);
    CAB_GLASS_COORD = vec2(0.5, 0.5);
    TOP_IMAGE_COORD = vec2(0.5, 0.5);
    SCREEN_CURVED_COORD = vec2(0.5, 0.5);
    TUBE_CURVED_COORD = vec2(0.5, 0.5);
    TUBE_DIFFUSE_CURVED_COORD = vec2(0.5, 0.5);
    BEZEL_OUTSIDE_CURVED_COORD = vec2(0.5, 0.5);
    FRAME_OUTSIDE_CURVED_COORD = vec2(0.5, 0.5);
    BACKGROUND_CURVED_COORD = vec2(0.5, 0.5);
    LED_CURVED_COORD = vec2(0.5, 0.5);
    DEVICE_CURVED_COORD = vec2(0.5, 0.5);
    DEVICELED_CURVED_COORD = vec2(0.5, 0.5);
    DECAL_CURVED_COORD = vec2(0.5, 0.5);
    CAB_GLASS_CURVED_COORD = vec2(0.5, 0.5);
    TOP_IMAGE_CURVED_COORD = vec2(0.5, 0.5);
    float _e985 = _group_0_binding_0_fs.HSM_RESOLUTION_DEBUG_ON;
    HSM_RESOLUTION_DEBUG_ON = _e985;
    float _e987 = _group_0_binding_0_fs.HSM_GLOBAL_GRAPHICS_BRIGHTNESS;
    HSM_GLOBAL_GRAPHICS_BRIGHTNESS = (_e987 / 100.0);
    float _e990 = _group_0_binding_0_fs.HSM_STATIC_LAYERS_GAMMA;
    HSM_STATIC_LAYERS_GAMMA = _e990;
    float _e992 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_OPACITY;
    HSM_AMBIENT_LIGHTING_OPACITY = (_e992 / 100.0);
    float _e995 = _group_0_binding_0_fs.HSM_AMBIENT1_OPACITY;
    float _e998 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_OPACITY;
    HSM_AMBIENT1_OPACITY = (((_e995 / 100.0) * _e998) / 100.0);
    float _e1002 = _group_0_binding_0_fs.HSM_AMBIENT2_OPACITY;
    float _e1005 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_OPACITY;
    HSM_AMBIENT2_OPACITY = (((_e1002 / 100.0) * _e1005) / 100.0);
    float _e1009 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_SWAP_IMAGE_MODE;
    HSM_AMBIENT_LIGHTING_SWAP_IMAGE_MODE = _e1009;
    float _e1011 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_ON;
    HSM_SINDEN_BORDER_ON = _e1011;
    float _e1013 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_BRIGHTNESS;
    HSM_SINDEN_BORDER_BRIGHTNESS = (_e1013 / 100.0);
    float _e1016 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_THICKNESS;
    HSM_SINDEN_BORDER_THICKNESS = (_e1016 / 100.0);
    float _e1019 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_EMPTY_TUBE_COMPENSATION;
    HSM_SINDEN_BORDER_EMPTY_TUBE_COMPENSATION = _e1019;
    float _e1021 = _group_0_binding_0_fs.HSM_VIEWPORT_ZOOM;
    HSM_VIEWPORT_ZOOM = (_e1021 / 100.0);
    float _e1024 = _group_0_binding_0_fs.HSM_VIEWPORT_ZOOM_MASK;
    HSM_VIEWPORT_ZOOM_MASK = _e1024;
    float _e1026 = _group_0_binding_0_fs.HSM_VIEWPORT_POSITION_X;
    HSM_VIEWPORT_POSITION_X = ((-1.0 * _e1026) / 1000.0);
    float _e1030 = _group_0_binding_0_fs.HSM_VIEWPORT_POSITION_Y;
    HSM_VIEWPORT_POSITION_Y = ((-1.0 * _e1030) / 1000.0);
    float _e1034 = _group_0_binding_0_fs.HSM_FLIP_VIEWPORT_VERTICAL;
    HSM_FLIP_VIEWPORT_VERTICAL = -(((_e1034 * 2.0) - 1.0));
    float _e1039 = _group_0_binding_0_fs.HSM_FLIP_VIEWPORT_HORIZONTAL;
    HSM_FLIP_VIEWPORT_HORIZONTAL = -(((_e1039 * 2.0) - 1.0));
    float _e1044 = _group_0_binding_0_fs.HSM_FLIP_CORE_VERTICAL;
    HSM_FLIP_CORE_VERTICAL = -(((_e1044 * 2.0) - 1.0));
    float _e1049 = _group_0_binding_0_fs.HSM_FLIP_CORE_HORIZONTAL;
    HSM_FLIP_CORE_HORIZONTAL = -(((_e1049 * 2.0) - 1.0));
    float _e1054 = _group_0_binding_0_fs.HSM_ROTATE_CORE_IMAGE;
    HSM_ROTATE_CORE_IMAGE = _e1054;
    float _e1056 = _group_0_binding_0_fs.HSM_ASPECT_RATIO_ORIENTATION;
    HSM_ASPECT_RATIO_ORIENTATION = _e1056;
    float _e1058 = _group_0_binding_0_fs.HSM_ASPECT_RATIO_MODE;
    HSM_ASPECT_RATIO_MODE = _e1058;
    float _e1060 = _group_0_binding_0_fs.HSM_ASPECT_RATIO_EXPLICIT;
    HSM_ASPECT_RATIO_EXPLICIT = _e1060;
    float _e1062 = _group_0_binding_0_fs.HSM_VERTICAL_PRESET;
    HSM_VERTICAL_PRESET = _e1062;
    float _e1064 = _group_0_binding_0_fs.HSM_INT_SCALE_MAX_HEIGHT;
    HSM_INT_SCALE_MAX_HEIGHT = (_e1064 / 100.0);
    float _e1067 = _group_0_binding_0_fs.HSM_NON_INTEGER_SCALE;
    HSM_NON_INTEGER_SCALE = (_e1067 / 100.0);
    float _e1070 = _group_0_binding_0_fs.HSM_USE_PHYSICAL_SIZE_FOR_NON_INTEGER;
    HSM_USE_PHYSICAL_SIZE_FOR_NON_INTEGER = _e1070;
    float _e1072 = _group_0_binding_0_fs.HSM_PHYSICAL_MONITOR_ASPECT_RATIO;
    HSM_PHYSICAL_MONITOR_ASPECT_RATIO = _e1072;
    float _e1074 = _group_0_binding_0_fs.HSM_PHYSICAL_MONITOR_DIAGONAL_SIZE;
    HSM_PHYSICAL_MONITOR_DIAGONAL_SIZE = _e1074;
    float _e1076 = _group_0_binding_0_fs.HSM_PHYSICAL_SIM_TUBE_DIAGONAL_SIZE;
    HSM_PHYSICAL_SIM_TUBE_DIAGONAL_SIZE = _e1076;
    float _e1078 = _group_0_binding_0_fs.HSM_USE_IMAGE_FOR_PLACEMENT;
    HSM_USE_IMAGE_FOR_PLACEMENT = _e1078;
    float _e1080 = _group_0_binding_0_fs.HSM_PLACEMENT_IMAGE_USE_HORIZONTAL;
    HSM_PLACEMENT_IMAGE_USE_HORIZONTAL = _e1080;
    float _e1082 = _group_0_binding_0_fs.HSM_PLACEMENT_IMAGE_MODE;
    HSM_PLACEMENT_IMAGE_MODE = _e1082;
    float _e1084 = _group_0_binding_0_fs.HSM_NON_INTEGER_SCALE_OFFSET;
    HSM_NON_INTEGER_SCALE_OFFSET = (_e1084 / 100.0);
    float _e1087 = _group_0_binding_0_fs.HSM_USE_SNAP_TO_CLOSEST_INT_SCALE;
    HSM_USE_SNAP_TO_CLOSEST_INT_SCALE = _e1087;
    float _e1088 = HSM_USE_SNAP_TO_CLOSEST_INT_SCALE;
    if ((_e1088 > 0.5)) {
        float _e1091 = _group_0_binding_0_fs.HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE;
        local_28 = (_e1091 / 100.0);
    } else {
        local_28 = 0.0;
    }
    float _e1093 = local_28;
    HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE = _e1093;
    float _e1095 = _group_0_binding_0_fs.HSM_SCREEN_POSITION_X;
    HSM_SCREEN_POSITION_X = (_e1095 / 1000.0);
    float _e1098 = _group_0_binding_0_fs.HSM_SCREEN_POSITION_Y;
    HSM_SCREEN_POSITION_Y = ((-1.0 * _e1098) / 1000.0);
    float _e1102 = _group_0_binding_0_fs.HSM_CROP_MODE;
    HSM_CROP_MODE = _e1102;
    float _e1104 = _group_0_binding_0_fs.HSM_CROP_PERCENT_ZOOM;
    HSM_CROP_PERCENT_ZOOM = (_e1104 / 100.0);
    float _e1107 = _group_0_binding_0_fs.HSM_CROP_PERCENT_TOP;
    HSM_CROP_PERCENT_TOP = (_e1107 / 100.0);
    float _e1110 = _group_0_binding_0_fs.HSM_CROP_PERCENT_BOTTOM;
    HSM_CROP_PERCENT_BOTTOM = (_e1110 / 100.0);
    float _e1113 = _group_0_binding_0_fs.HSM_CROP_PERCENT_LEFT;
    HSM_CROP_PERCENT_LEFT = (_e1113 / 100.0);
    float _e1116 = _group_0_binding_0_fs.HSM_CROP_PERCENT_RIGHT;
    HSM_CROP_PERCENT_RIGHT = (_e1116 / 100.0);
    float _e1119 = _group_0_binding_0_fs.HSM_CROP_BLACK_THRESHOLD;
    HSM_CROP_BLACK_THRESHOLD = (_e1119 / 100.0);
    float _e1122 = _group_0_binding_0_fs.HSM_CORE_RES_SAMPLING_MULT_SCANLINE_DIR;
    HSM_CORE_RES_SAMPLING_MULT_SCANLINE_DIR = (_e1122 / 100.0);
    float _e1125 = _group_0_binding_0_fs.HSM_DOWNSAMPLE_BLUR_SCANLINE_DIR;
    HSM_DOWNSAMPLE_BLUR_SCANLINE_DIR = (_e1125 / 100.0);
    float _e1128 = _group_0_binding_0_fs.HSM_CORE_RES_SAMPLING_MULT_OPPOSITE_DIR;
    HSM_CORE_RES_SAMPLING_MULT_OPPOSITE_DIR = (_e1128 / 100.0);
    float _e1131 = _group_0_binding_0_fs.HSM_DOWNSAMPLE_BLUR_OPPOSITE_DIR;
    HSM_DOWNSAMPLE_BLUR_OPPOSITE_DIR = (_e1131 / 100.0);
    float _e1134 = _group_0_binding_0_fs.HSM_SCANLINE_DIRECTION;
    HSM_SCANLINE_DIRECTION = _e1134;
    HSM_USE_GEOM = 0.0;
    float _e1136 = _group_0_binding_0_fs.HSM_CURVATURE_MODE;
    HSM_CURVATURE_MODE = _e1136;
    float _e1138 = _group_0_binding_0_fs.HSM_CURVATURE_3D_RADIUS;
    HSM_CURVATURE_3D_RADIUS = (_e1138 / 100.0);
    float _e1141 = _group_0_binding_0_fs.HSM_CURVATURE_3D_VIEW_DIST;
    HSM_CURVATURE_3D_VIEW_DIST = (_e1141 / 100.0);
    float _e1144 = _group_0_binding_0_fs.HSM_CURVATURE_3D_TILT_ANGLE_X;
    HSM_CURVATURE_3D_TILT_ANGLE_X = (_e1144 / 100.0);
    float _e1147 = _group_0_binding_0_fs.HSM_CURVATURE_3D_TILT_ANGLE_Y;
    HSM_CURVATURE_3D_TILT_ANGLE_Y = (_e1147 / 100.0);
    float _e1150 = _group_0_binding_0_fs.HSM_CRT_CURVATURE_SCALE;
    HSM_CRT_CURVATURE_SCALE = (_e1150 / 100.0);
    float _e1153 = _group_0_binding_0_fs.HSM_CACHE_GRAPHICS_ON;
    HSM_CACHE_GRAPHICS_ON = _e1153;
    float _e1155 = _group_0_binding_0_fs.HSM_CACHE_UPDATE_INDICATOR_MODE;
    HSM_CACHE_UPDATE_INDICATOR_MODE = _e1155;
    float _e1157 = _group_0_binding_0_fs.HSM_AB_COMPARE_SHOW_MODE;
    HSM_AB_COMPARE_SHOW_MODE = _e1157;
    float _e1159 = _group_0_binding_0_fs.HSM_AB_COMPARE_AREA;
    HSM_AB_COMPARE_AREA = _e1159;
    float _e1161 = _group_0_binding_0_fs.HSM_AB_COMPARE_SPLIT_POSITION;
    HSM_AB_COMPARE_SPLIT_POSITION = (_e1161 / 100.0);
    float _e1164 = _group_0_binding_0_fs.HSM_AB_COMPARE_FREEZE_CRT_TUBE;
    HSM_AB_COMPARE_FREEZE_CRT_TUBE = _e1164;
    float _e1166 = _group_0_binding_0_fs.HSM_AB_COMPARE_FREEZE_GRAPHICS;
    HSM_AB_COMPARE_FREEZE_GRAPHICS = _e1166;
    float _e1168 = _group_0_binding_0_fs.HSM_SHOW_PASS_INDEX;
    HSM_SHOW_PASS_INDEX = _e1168;
    float _e1170 = _group_0_binding_0_fs.HSM_SHOW_PASS_APPLY_SCREEN_COORD;
    HSM_SHOW_PASS_APPLY_SCREEN_COORD = _e1170;
    float _e1172 = _group_0_binding_0_fs.HSM_SHOW_PASS_ALPHA;
    HSM_SHOW_PASS_ALPHA = _e1172;
    float _e1174 = _group_0_binding_0_fs.HSM_SCREEN_VIGNETTE_DUALSCREEN_VIS_MODE;
    HSM_SCREEN_VIGNETTE_DUALSCREEN_VIS_MODE = _e1174;
    float _e1176 = _group_0_binding_0_fs.HSM_MONOCHROME_DUALSCREEN_VIS_MODE;
    HSM_MONOCHROME_DUALSCREEN_VIS_MODE = _e1176;
    float _e1178 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_MODE;
    HSM_TUBE_DIFFUSE_MODE = _e1178;
    float _e1180 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_AMOUNT;
    HSM_TUBE_DIFFUSE_IMAGE_AMOUNT = (_e1180 / 100.0);
    float _e1183 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_DUALSCREEN_VIS_MODE;
    HSM_TUBE_DIFFUSE_IMAGE_DUALSCREEN_VIS_MODE = _e1183;
    float _e1185 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_COLORIZE_ON;
    HSM_TUBE_DIFFUSE_IMAGE_COLORIZE_ON = _e1185;
    float _e1187 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_HUE;
    HSM_TUBE_DIFFUSE_IMAGE_HUE = (_e1187 / 360.0);
    float _e1190 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_SATURATION;
    HSM_TUBE_DIFFUSE_IMAGE_SATURATION = (_e1190 / 100.0);
    float _e1193 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_BRIGHTNESS;
    HSM_TUBE_DIFFUSE_IMAGE_BRIGHTNESS = (_e1193 / 100.0);
    float _e1196 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_GAMMA;
    HSM_TUBE_DIFFUSE_IMAGE_GAMMA = _e1196;
    float _e1198 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_AMBIENT_LIGHTING;
    HSM_TUBE_DIFFUSE_IMAGE_AMBIENT_LIGHTING = (_e1198 / 100.0);
    float _e1201 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_AMBIENT2_LIGHTING;
    HSM_TUBE_DIFFUSE_IMAGE_AMBIENT2_LIGHTING = (_e1201 / 100.0);
    float _e1204 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_SCALE;
    HSM_TUBE_DIFFUSE_IMAGE_SCALE = (_e1204 / 100.0);
    float _e1207 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_SCALE_X;
    HSM_TUBE_DIFFUSE_IMAGE_SCALE_X = (_e1207 / 100.0);
    float _e1210 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_ROTATION;
    HSM_TUBE_DIFFUSE_IMAGE_ROTATION = _e1210;
    float _e1212 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_ON;
    HSM_TUBE_SHADOW_IMAGE_ON = _e1212;
    float _e1214 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_OPACITY;
    HSM_TUBE_SHADOW_IMAGE_OPACITY = (_e1214 / 100.0);
    float _e1217 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_POS_X;
    HSM_TUBE_SHADOW_IMAGE_POS_X = (_e1217 / 100.0);
    float _e1220 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_POS_Y;
    HSM_TUBE_SHADOW_IMAGE_POS_Y = (_e1220 / 100.0);
    float _e1223 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_SCALE_X;
    HSM_TUBE_SHADOW_IMAGE_SCALE_X = (_e1223 / 100.0);
    float _e1226 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_SCALE_Y;
    HSM_TUBE_SHADOW_IMAGE_SCALE_Y = (_e1226 / 100.0);
    float _e1229 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_CURVATURE_SCALE;
    HSM_TUBE_SHADOW_CURVATURE_SCALE = (_e1229 / 100.0);
    float _e1232 = _group_0_binding_0_fs.HSM_TUBE_STATIC_REFLECTION_IMAGE_ON;
    HSM_TUBE_STATIC_REFLECTION_IMAGE_ON = _e1232;
    float _e1234 = _group_0_binding_0_fs.HSM_TUBE_STATIC_REFLECTION_IMAGE_DUALSCREEN_VIS_MODE;
    HSM_TUBE_STATIC_REFLECTION_IMAGE_DUALSCREEN_VIS_MODE = _e1234;
    float _e1236 = _group_0_binding_0_fs.HSM_TUBE_STATIC_REFLECTION_IMAGE_OPACITY;
    HSM_TUBE_STATIC_REFLECTION_IMAGE_OPACITY = (_e1236 / 100.0);
    float _e1239 = _group_0_binding_0_fs.HSM_TUBE_STATIC_OPACITY_DIFFUSE_MULTIPLY;
    HSM_TUBE_STATIC_OPACITY_DIFFUSE_MULTIPLY = (_e1239 / 100.0);
    float _e1242 = _group_0_binding_0_fs.HSM_TUBE_STATIC_BLACK_LEVEL;
    HSM_TUBE_STATIC_BLACK_LEVEL = ((_e1242 / 1000.0) + 1.0);
    float _e1246 = _group_0_binding_0_fs.HSM_TUBE_STATIC_AMBIENT_LIGHTING;
    HSM_TUBE_STATIC_AMBIENT_LIGHTING = (_e1246 / 100.0);
    float _e1249 = _group_0_binding_0_fs.HSM_TUBE_STATIC_AMBIENT2_LIGHTING;
    HSM_TUBE_STATIC_AMBIENT2_LIGHTING = (_e1249 / 100.0);
    float _e1252 = _group_0_binding_0_fs.HSM_TUBE_STATIC_SCALE;
    HSM_TUBE_STATIC_SCALE = (_e1252 / 100.0);
    float _e1255 = _group_0_binding_0_fs.HSM_TUBE_STATIC_SCALE_X;
    HSM_TUBE_STATIC_SCALE_X = (_e1255 / 100.0);
    float _e1258 = _group_0_binding_0_fs.HSM_TUBE_STATIC_POS_X;
    HSM_TUBE_STATIC_POS_X = (_e1258 / -1000.0);
    float _e1261 = _group_0_binding_0_fs.HSM_TUBE_STATIC_POS_Y;
    HSM_TUBE_STATIC_POS_Y = (_e1261 / 1000.0);
    float _e1264 = _group_0_binding_0_fs.HSM_TUBE_STATIC_SHADOW_OPACITY;
    HSM_TUBE_STATIC_SHADOW_OPACITY = (_e1264 / 100.0);
    float _e1267 = _group_0_binding_0_fs.HSM_TUBE_STATIC_DITHER_SAMPLES;
    HSM_TUBE_STATIC_DITHER_SAMPLES = _e1267;
    float _e1269 = _group_0_binding_0_fs.HSM_TUBE_STATIC_DITHER_DISTANCE;
    HSM_TUBE_STATIC_DITHER_DISTANCE = _e1269;
    float _e1271 = _group_0_binding_0_fs.HSM_TUBE_STATIC_DITHER_AMOUNT;
    HSM_TUBE_STATIC_DITHER_AMOUNT = _e1271;
    float _e1273 = _group_0_binding_0_fs.HSM_TUBE_OPACITY;
    HSM_TUBE_OPACITY = (_e1273 / 100.0);
    float _e1276 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_ON;
    HSM_TUBE_COLORED_GEL_IMAGE_ON = _e1276;
    float _e1278 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_SCALE;
    HSM_TUBE_COLORED_GEL_IMAGE_SCALE = (_e1278 / 100.0);
    float _e1281 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_FLIP_HORIZONTAL;
    HSM_TUBE_COLORED_GEL_IMAGE_FLIP_HORIZONTAL = -(((_e1281 * 2.0) - 1.0));
    float _e1286 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_FLIP_VERTICAL;
    HSM_TUBE_COLORED_GEL_IMAGE_FLIP_VERTICAL = -(((_e1286 * 2.0) - 1.0));
    float _e1291 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_DUALSCREEN_VIS_MODE;
    HSM_TUBE_COLORED_GEL_IMAGE_DUALSCREEN_VIS_MODE = _e1291;
    float _e1293 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_MULTIPLY_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_MULTIPLY_AMOUNT = (_e1293 / 100.0);
    float _e1296 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_ADDITIVE_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_ADDITIVE_AMOUNT = (_e1296 / 100.0);
    float _e1299 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_AMOUNT = (_e1299 / 100.0);
    float _e1302 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_TRANSPARENCY_THRESHOLD;
    HSM_TUBE_COLORED_GEL_IMAGE_TRANSPARENCY_THRESHOLD = (_e1302 / 100.0);
    float _e1305 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_BRIGHTNESS;
    HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_BRIGHTNESS = (_e1305 / 100.0);
    float _e1308 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_VIGNETTE;
    HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_VIGNETTE = (_e1308 / 100.0);
    float _e1311 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_FAKE_SCANLINE_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_FAKE_SCANLINE_AMOUNT = (_e1311 / 100.0);
    float _e1314 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT_LIGHTING;
    HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT_LIGHTING = (_e1314 / 100.0);
    float _e1317 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT2_LIGHTING;
    HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT2_LIGHTING = (_e1317 / 100.0);
    HSM_SHOW_CRT_ON_TOP_OF_COLORED_GEL = 0.0;
    float _e1320 = _group_0_binding_0_fs.HSM_DUALSCREEN_MODE;
    HSM_DUALSCREEN_MODE = _e1320;
    float _e1322 = _group_0_binding_0_fs.HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE;
    HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE = _e1322;
    float _e1324 = _group_0_binding_0_fs.HSM_DUALSCREEN_CORE_IMAGE_SWAP_SCREENS;
    HSM_DUALSCREEN_CORE_IMAGE_SWAP_SCREENS = _e1324;
    float _e1326 = _group_0_binding_0_fs.HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET;
    HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET = (_e1326 / 1000.0);
    float _e1329 = _group_0_binding_0_fs.HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION;
    HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION = (_e1329 / 1000.0);
    float _e1332 = _group_0_binding_0_fs.HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE;
    HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE = _e1332;
    float _e1334 = _group_0_binding_0_fs.HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS;
    HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS = (_e1334 / 1000.0);
    float _e1337 = _group_0_binding_0_fs.HSM_2ND_SCREEN_ASPECT_RATIO_MODE;
    HSM_2ND_SCREEN_ASPECT_RATIO_MODE = _e1337;
    float _e1339 = _group_0_binding_0_fs.HSM_2ND_SCREEN_INDEPENDENT_SCALE;
    HSM_2ND_SCREEN_INDEPENDENT_SCALE = _e1339;
    float _e1341 = _group_0_binding_0_fs.HSM_2ND_SCREEN_SCALE_OFFSET;
    HSM_2ND_SCREEN_SCALE_OFFSET = (_e1341 / 100.0);
    float _e1344 = _group_0_binding_0_fs.HSM_2ND_SCREEN_POS_X;
    HSM_2ND_SCREEN_POS_X = (_e1344 / 1000.0);
    float _e1347 = _group_0_binding_0_fs.HSM_2ND_SCREEN_POS_Y;
    HSM_2ND_SCREEN_POS_Y = (_e1347 / 1000.0);
    float _e1350 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_ZOOM;
    HSM_2ND_SCREEN_CROP_PERCENT_ZOOM = (_e1350 / 100.0);
    float _e1353 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_TOP;
    HSM_2ND_SCREEN_CROP_PERCENT_TOP = (_e1353 / 100.0);
    float _e1356 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_BOTTOM;
    HSM_2ND_SCREEN_CROP_PERCENT_BOTTOM = (_e1356 / 100.0);
    float _e1359 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_LEFT;
    HSM_2ND_SCREEN_CROP_PERCENT_LEFT = (_e1359 / 100.0);
    float _e1362 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_RIGHT;
    HSM_2ND_SCREEN_CROP_PERCENT_RIGHT = (_e1362 / 100.0);
    float _e1365 = _group_0_binding_0_fs.HSM_SCREEN_REFLECTION_SCALE;
    HSM_SCREEN_REFLECTION_SCALE = (_e1365 / 100.0);
    float _e1368 = _group_0_binding_0_fs.HSM_SCREEN_REFLECTION_POS_X;
    HSM_SCREEN_REFLECTION_POS_X = (_e1368 / 600.0);
    float _e1371 = _group_0_binding_0_fs.HSM_SCREEN_REFLECTION_POS_Y;
    HSM_SCREEN_REFLECTION_POS_Y = (_e1371 / 600.0);
    float _e1374 = _group_0_binding_0_fs.HSM_AMBIENT1_HUE;
    HSM_AMBIENT1_HUE = (_e1374 / 360.0);
    float _e1377 = _group_0_binding_0_fs.HSM_AMBIENT1_SATURATION;
    HSM_AMBIENT1_SATURATION = (_e1377 / 100.0);
    float _e1380 = _group_0_binding_0_fs.HSM_AMBIENT1_VALUE;
    HSM_AMBIENT1_VALUE = (_e1380 / 100.0);
    float _e1383 = _group_0_binding_0_fs.HSM_AMBIENT1_CONTRAST;
    HSM_AMBIENT1_CONTRAST = (_e1383 / 100.0);
    float _e1386 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE_KEEP_ASPECT;
    HSM_AMBIENT1_SCALE_KEEP_ASPECT = _e1386;
    float _e1388 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE_INHERIT_MODE;
    HSM_AMBIENT1_SCALE_INHERIT_MODE = _e1388;
    float _e1390 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE;
    HSM_AMBIENT1_SCALE = (_e1390 / 100.0);
    float _e1393 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE_X;
    HSM_AMBIENT1_SCALE_X = (_e1393 / 100.0);
    float _e1396 = _group_0_binding_0_fs.HSM_AMBIENT1_ROTATE;
    HSM_AMBIENT1_ROTATE = _e1396;
    float _e1398 = _group_0_binding_0_fs.HSM_AMBIENT1_MIRROR_HORZ;
    HSM_AMBIENT1_MIRROR_HORZ = _e1398;
    float _e1400 = _group_0_binding_0_fs.HSM_AMBIENT1_POS_INHERIT_MODE;
    HSM_AMBIENT1_POS_INHERIT_MODE = _e1400;
    float _e1402 = _group_0_binding_0_fs.HSM_AMBIENT1_POSITION_X;
    HSM_AMBIENT1_POSITION_X = (_e1402 / -1000.0);
    float _e1405 = _group_0_binding_0_fs.HSM_AMBIENT1_POSITION_Y;
    HSM_AMBIENT1_POSITION_Y = ((-1.0 * _e1405) / -1000.0);
    HSM_AMBIENT1_DITHERING_SAMPLES = 0.0;
    float _e1409 = _group_0_binding_0_fs.HSM_AMBIENT2_HUE;
    HSM_AMBIENT2_HUE = (_e1409 / 360.0);
    float _e1412 = _group_0_binding_0_fs.HSM_AMBIENT2_SATURATION;
    HSM_AMBIENT2_SATURATION = (_e1412 / 100.0);
    float _e1415 = _group_0_binding_0_fs.HSM_AMBIENT2_VALUE;
    HSM_AMBIENT2_VALUE = (_e1415 / 100.0);
    float _e1418 = _group_0_binding_0_fs.HSM_AMBIENT2_CONTRAST;
    HSM_AMBIENT2_CONTRAST = (_e1418 / 100.0);
    float _e1421 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE_KEEP_ASPECT;
    HSM_AMBIENT2_SCALE_KEEP_ASPECT = _e1421;
    float _e1423 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE_INHERIT_MODE;
    HSM_AMBIENT2_SCALE_INHERIT_MODE = _e1423;
    float _e1425 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE;
    HSM_AMBIENT2_SCALE = (_e1425 / 100.0);
    float _e1428 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE_X;
    HSM_AMBIENT2_SCALE_X = (_e1428 / 100.0);
    float _e1431 = _group_0_binding_0_fs.HSM_AMBIENT2_ROTATE;
    HSM_AMBIENT2_ROTATE = _e1431;
    float _e1433 = _group_0_binding_0_fs.HSM_AMBIENT2_MIRROR_HORZ;
    HSM_AMBIENT2_MIRROR_HORZ = _e1433;
    float _e1435 = _group_0_binding_0_fs.HSM_AMBIENT2_POS_INHERIT_MODE;
    HSM_AMBIENT2_POS_INHERIT_MODE = _e1435;
    float _e1437 = _group_0_binding_0_fs.HSM_AMBIENT2_POSITION_X;
    HSM_AMBIENT2_POSITION_X = (_e1437 / -1000.0);
    float _e1440 = _group_0_binding_0_fs.HSM_AMBIENT2_POSITION_Y;
    HSM_AMBIENT2_POSITION_Y = ((-1.0 * _e1440) / -1000.0);
    float _e1444 = _group_0_binding_0_fs.HSM_BZL_OPACITY;
    HSM_BZL_OPACITY = (_e1444 / 100.0);
    float _e1447 = _group_0_binding_0_fs.HSM_BZL_BLEND_MODE;
    HSM_BZL_BLEND_MODE = _e1447;
    float _e1449 = _group_0_binding_0_fs.HSM_BZL_WIDTH;
    HSM_BZL_WIDTH = (_e1449 * 0.0008624);
    float _e1452 = _group_0_binding_0_fs.HSM_BZL_HEIGHT;
    HSM_BZL_HEIGHT = (_e1452 * 0.0008732);
    float _e1455 = _group_0_binding_0_fs.HSM_BZL_INNER_CORNER_RADIUS_SCALE;
    HSM_BZL_INNER_CORNER_RADIUS_SCALE = (_e1455 / 100.0);
    SOURCE_MATTE_PREMULTIPLIED = 0.0;
    SOURCE_MATTE_WHITE = 1.0;
    SOURCE_MATTE_NONE = 2.0;
    BLEND_MODE_OFF = 0.0;
    BLEND_MODE_NORMAL = 1.0;
    BLEND_MODE_ADD = 2.0;
    BLEND_MODE_MULTIPLY = 3.0;
    CURVATURE_MODE_OFF = 0.0;
    CURVATURE_MODE_2D = 1.0;
    CURVATURE_MODE_2D_CYLINDER = 2.0;
    CURVATURE_MODE_3D_1_ = 3.0;
    CURVATURE_MODE_3D_2_ = 4.0;
    CURVATURE_MODE_3D_CYLINDER = 5.0;
    float _e1458 = _group_0_binding_5_fs.g_lum_fix;
    lum_exp = ((_e1458 == 1.0) ? 1.0669456 : 1.0);
    vec2 _e1461 = vTexCoord_1;
    vec4 _e1462 = texture(_group_0_binding_2_fs, vec2(_e1461));
    src_rgba = _e1462;
    vec4 _e1463 = src_rgba;
    float _e1465 = lum_exp;
    src = (_e1463.xyz * _e1465);
    float _e1468 = _group_0_binding_0_fs.g_grade_on;
    if ((_e1468 == 0.0)) {
        vec4 _e1470 = src_rgba;
        FragColor = _e1470;
        return;
    }
    float _e1472 = _group_0_binding_0_fs.g_SMS_bl;
    if ((_e1472 > 0.0)) {
        vec3 _e1474 = src;
        local_29 = pow(_e1474, vec3(1.0, 1.0, 0.86206895));
    } else {
        vec3 _e1476 = src;
        local_29 = _e1476;
    }
    vec3 _e1477 = local_29;
    src = _e1477;
    float _e1479 = _group_0_binding_0_fs.g_MD_Pal;
    if ((_e1479 > 0.0)) {
        float _e1482 = src[0u];
        param_34 = _e1482;
        param_35 = 2.57842;
        param_36 = 0.520674;
        float _e1483 = contrast_sigmoid_inv_u0028_f1_u003b_f1_u003b_f1_u003b(param_34, param_35, param_36);
        float _e1485 = src[1u];
        param_37 = _e1485;
        param_38 = 2.57842;
        param_39 = 0.520674;
        float _e1486 = contrast_sigmoid_inv_u0028_f1_u003b_f1_u003b_f1_u003b(param_37, param_38, param_39);
        float _e1488 = src[2u];
        param_40 = _e1488;
        param_41 = 2.57842;
        param_42 = 0.520674;
        float _e1489 = contrast_sigmoid_inv_u0028_f1_u003b_f1_u003b_f1_u003b(param_40, param_41, param_42);
        local_30 = vec3(_e1483, _e1486, _e1489);
    } else {
        vec3 _e1491 = src;
        local_30 = _e1491;
    }
    vec3 _e1492 = local_30;
    src = _e1492;
    float _e1494 = _group_0_binding_5_fs.g_crtgamut;
    NTSC_U_2 = (_e1494 < 2.0);
    param_43 = 0.4358123;
    float _e1496 = Quantize8_u0028_f1_u003b(param_43);
    param_44 = 0.6158577;
    float _e1497 = Quantize8_u0028_f1_u003b(param_44);
    UVmax = vec2(_e1496, _e1497);
    bool _e1499 = NTSC_U_2;
    Ymax = mix(vec2(0.0, 235.0), vec2(16.0, 235.0), bvec2(_e1499));
    bool _e1502 = NTSC_U_2;
    vec3 _e1504 = src;
    param_45 = _e1504;
    param_46 = (_e1502 ? 1.0 : 0.0);
    vec3 _e1505 = r601_YUV_u0028_vf3_u003b_f1_u003b(param_45, param_46);
    param_47 = _e1505;
    vec3 _e1506 = Quantize8_f3_u0028_vf3_u003b(param_47);
    float _e1508 = Ymax[0u];
    float _e1510 = UVmax[0u];
    float _e1513 = UVmax[1u];
    float _e1517 = Ymax[1u];
    float _e1519 = UVmax[0u];
    float _e1521 = UVmax[1u];
    col_2 = (clamp(_e1506, vec3(_e1508, -(_e1510), -(_e1513)), vec3(_e1517, _e1519, _e1521)) / vec3(255.0));
    float _e1527 = _group_0_binding_5_fs.g_hue_degrees;
    hue_radians = ((_e1527 * 3.1415927) / 180.0);
    float _e1530 = hue_radians;
    float _e1532 = col_2[2u];
    bool _e1533 = (_e1532 == 0.0);
    phi_2465_ = _e1533;
    if (_e1533) {
        float _e1535 = col_2[1u];
        phi_2465_ = (_e1535 == 0.0);
    }
    bool _e1538 = phi_2465_;
    if (_e1538) {
        local_31 = 0.0;
    } else {
        float _e1540 = col_2[2u];
        float _e1542 = col_2[1u];
        local_31 = atan(_e1540, _e1542);
    }
    float _e1544 = local_31;
    hue = (_e1530 + _e1544);
    float _e1547 = col_2[2u];
    float _e1549 = col_2[2u];
    float _e1552 = col_2[1u];
    float _e1554 = col_2[1u];
    chroma = sqrt(((_e1547 * _e1549) + (_e1552 * _e1554)));
    float _e1558 = chroma;
    float _e1559 = hue;
    float _e1564 = _group_0_binding_5_fs.g_U_SHIFT;
    float _e1565 = (((_e1558 * cos(_e1559)) + 1.0) + _e1564);
    float _e1572 = _group_0_binding_5_fs.g_U_MUL;
    col_2[1u] = (((_e1565 - (floor((_e1565 / 2.0)) * 2.0)) - 1.0) * _e1572);
    float _e1575 = chroma;
    float _e1576 = hue;
    float _e1581 = _group_0_binding_5_fs.g_V_SHIFT;
    float _e1582 = (((_e1575 * sin(_e1576)) + 1.0) + _e1581);
    float _e1589 = _group_0_binding_5_fs.g_V_MUL;
    col_2[2u] = (((_e1582 - (floor((_e1582 / 2.0)) * 2.0)) - 1.0) * _e1589);
    float _e1593 = _group_0_binding_5_fs.g_signal_type;
    if ((_e1593 > 0.0)) {
        bool _e1595 = NTSC_U_2;
        vec3 _e1597 = col_2;
        param_48 = _e1597;
        param_49 = (_e1595 ? 1.0 : 0.0);
        vec3 _e1598 = YUV_r601_u0028_vf3_u003b_f1_u003b(param_48, param_49);
        param_50 = _e1598;
        vec3 _e1599 = Quantize8_f3_u0028_vf3_u003b(param_50);
        local_32 = max((_e1599 / vec3(255.0)), vec3(0.0));
    } else {
        vec3 _e1604 = src;
        local_32 = _e1604;
    }
    vec3 _e1605 = local_32;
    col_2 = _e1605;
    float _e1607 = _group_0_binding_5_fs.g_CRT_l;
    vec3 _e1617 = col_2;
    param_51 = _e1617;
    param_52 = (-((100000.0 * log(((72981.0 - (500000.0 / (3.0 * max(2.3, _e1607)))) / 9058.0)))) / 945461.0);
    float _e1619 = _group_0_binding_5_fs.g_CRT_b;
    param_53 = _e1619;
    float _e1621 = _group_0_binding_5_fs.g_CRT_c;
    param_54 = _e1621;
    vec3 _e1622 = EOTF_1886a_f3_u0028_vf3_u003b_f1_u003b_f1_u003b_f1_u003b(param_51, param_52, param_53, param_54);
    col_2 = _e1622;
    vec3 _e1623 = col_2;
    vec3 _e1625 = max(_e1623, vec3(0.0));
    screen = vec4(_e1625.x, _e1625.y, _e1625.z, 1.0);
    float _e1631 = _group_0_binding_5_fs.wlr;
    float _e1633 = _group_0_binding_5_fs.rg;
    float _e1635 = _group_0_binding_5_fs.rb;
    float _e1637 = _group_0_binding_5_fs.gr;
    float _e1639 = _group_0_binding_5_fs.wlg;
    float _e1641 = _group_0_binding_5_fs.gb;
    float _e1643 = _group_0_binding_5_fs.br;
    float _e1645 = _group_0_binding_5_fs.bg;
    float _e1647 = _group_0_binding_5_fs.wlb;
    float _e1649 = _group_0_binding_5_fs.blr;
    float _e1652 = _group_0_binding_5_fs.blg;
    float _e1655 = _group_0_binding_5_fs.blb;
    color_9 = mat4x4(vec4(_e1631, _e1633, _e1635, 0.0), vec4(_e1637, _e1639, _e1641, 0.0), vec4(_e1643, _e1645, _e1647, 0.0), vec4((_e1649 / 20.0), (_e1652 / 20.0), (_e1655 / 20.0), 0.0));
    mat4x4 _e1662 = color_9;
    vec4 _e1664 = screen;
    screen = (_e1664 * transpose(_e1662));
    float _e1667 = _group_0_binding_5_fs.g_crtgamut;
    if ((_e1667 == -3.0)) {
        m_in = mat3x3(vec3(0.63, 0.31, 0.155), vec3(0.34, 0.595, 0.07), vec3(0.03, 0.095, 0.775));
    } else {
        float _e1670 = _group_0_binding_5_fs.g_crtgamut;
        if ((_e1670 == -2.0)) {
            m_in = mat3x3(vec3(0.64, 0.341, 0.15), vec3(0.335, 0.586, 0.07), vec3(0.025, 0.073, 0.78));
        } else {
            float _e1673 = _group_0_binding_5_fs.g_crtgamut;
            if ((_e1673 == -1.0)) {
                m_in = mat3x3(vec3(0.647, 0.282, 0.1472), vec3(0.343, 0.62, 0.0642), vec3(0.01, 0.098, 0.7886));
            } else {
                float _e1676 = _group_0_binding_5_fs.g_crtgamut;
                if ((_e1676 == 1.0)) {
                    m_in = mat3x3(vec3(0.6661, 0.3134, 0.1472), vec3(0.3329, 0.631, 0.0642), vec3(0.001, 0.0556, 0.7886));
                } else {
                    float _e1679 = _group_0_binding_5_fs.g_crtgamut;
                    if ((_e1679 == 2.0)) {
                        m_in = mat3x3(vec3(0.625, 0.28, 0.152), vec3(0.35, 0.605, 0.062), vec3(0.025, 0.115, 0.786));
                    } else {
                        float _e1682 = _group_0_binding_5_fs.g_crtgamut;
                        if ((_e1682 == 3.0)) {
                            m_in = mat3x3(vec3(0.64, 0.29, 0.15), vec3(0.33, 0.6, 0.06), vec3(0.03, 0.11, 0.79));
                        } else {
                            m_in = mat3x3(vec3(0.64, 0.3, 0.15), vec3(0.33, 0.6, 0.06), vec3(0.03, 0.1, 0.79));
                        }
                    }
                }
            }
        }
    }
    float _e1685 = _group_0_binding_5_fs.g_space_out;
    if ((_e1685 == 1.0)) {
        m_ou = mat3x3(vec3(0.68, 0.265, 0.15), vec3(0.32, 0.69, 0.06), vec3(0.0, 0.045, 0.79));
    } else {
        float _e1688 = _group_0_binding_5_fs.g_space_out;
        if ((_e1688 == 2.0)) {
            m_ou = mat3x3(vec3(0.7079178, 0.1702372, 0.13137063), vec3(0.29202712, 0.79651856, 0.045875978), vec3(5.5099e-5, 0.033244263, 0.82275337));
        } else {
            float _e1691 = _group_0_binding_5_fs.g_space_out;
            if ((_e1691 == 3.0)) {
                m_ou = mat3x3(vec3(0.64, 0.21, 0.15), vec3(0.33, 0.71, 0.06), vec3(0.03, 0.08, 0.79));
            } else {
                m_ou = mat3x3(vec3(0.64, 0.3, 0.15), vec3(0.33, 0.6, 0.06), vec3(0.03, 0.1, 0.79));
            }
        }
    }
    float _e1694 = _group_0_binding_5_fs.g_signal_type;
    mat3x3 _e1696 = m_in;
    mat3x3 _e1697 = m_ou;
    bool _e1712 = ((_e1694 == 0.0) && ((all(equal(_e1696[0], _e1697[0])) && all(equal(_e1696[1], _e1697[1]))) && all(equal(_e1696[2], _e1697[2]))));
    phi_2799_ = _e1712;
    if (_e1712) {
        float _e1714 = _group_0_binding_0_fs.wp_temperature;
        phi_2799_ = (6499.0 < _e1714);
    }
    bool _e1717 = phi_2799_;
    phi_2806_ = _e1717;
    if (_e1717) {
        float _e1719 = _group_0_binding_0_fs.wp_temperature;
        phi_2806_ = (_e1719 < 6505.0);
    }
    bool _e1722 = phi_2806_;
    if (_e1722) {
        vec4 _e1723 = screen;
        local_33 = _e1723.xyz;
    } else {
        vec4 _e1725 = screen;
        param_55 = _e1725.xyz;
        float _e1728 = _group_0_binding_0_fs.wp_temperature;
        param_56 = _e1728;
        mat3x3 _e1729 = m_in;
        param_57 = _e1729;
        mat3x3 _e1730 = m_ou;
        param_58 = _e1730;
        vec3 _e1731 = wp_adjust_u0028_vf3_u003b_f1_u003b_mf33_u003b_mf33_u003b(param_55, param_56, param_57, param_58);
        local_33 = _e1731;
    }
    vec3 _e1732 = local_33;
    col_2 = _e1732;
    mat3x3 _e1733 = m_in;
    param_59 = _e1733;
    mat3x3 _e1734 = RGB_to_XYZ_mat_u0028_mf33_u003b(param_59);
    coeff = _e1734[1];
    vec4 _e1736 = screen;
    param_60 = _e1736.xyz;
    mat3x3 _e1738 = m_in;
    param_61 = _e1738;
    vec3 _e1739 = RGB_to_XYZ_u0028_vf3_u003b_mf33_u003b(param_60, param_61);
    src_h = (_e1739 * mat3x3(vec3(0.4002, 0.7075, -0.0807), vec3(-0.228, 1.15, 0.0612), vec3(0.0, 0.0, 0.9184)));
    float _e1742 = src_h[0u];
    if ((_e1742 >= 0.0)) {
        float _e1745 = src_h[0u];
        local_34 = pow(_e1745, 0.43);
    } else {
        float _e1748 = src_h[0u];
        local_34 = -(pow(-(_e1748), 0.43));
    }
    float _e1752 = local_34;
    src_h[0u] = _e1752;
    float _e1755 = src_h[1u];
    if ((_e1755 >= 0.0)) {
        float _e1758 = src_h[1u];
        local_35 = pow(_e1758, 0.43);
    } else {
        float _e1761 = src_h[1u];
        local_35 = -(pow(-(_e1761), 0.43));
    }
    float _e1765 = local_35;
    src_h[1u] = _e1765;
    float _e1768 = src_h[2u];
    if ((_e1768 >= 0.0)) {
        float _e1771 = src_h[2u];
        local_36 = pow(_e1771, 0.43);
    } else {
        float _e1774 = src_h[2u];
        local_36 = -(pow(-(_e1774), 0.43));
    }
    float _e1778 = local_36;
    src_h[2u] = _e1778;
    vec3 _e1780 = src_h;
    src_h = (_e1780 * mat3x3(vec3(0.4, 0.4, 0.2), vec3(4.455, -4.851, 0.396), vec3(0.8056, 0.3572, -1.1628)));
    float _e1783 = src_h[2u];
    float _e1785 = src_h[1u];
    hue_at = atan(_e1783, _e1785);
    float _e1788 = src_h[2u];
    float _e1790 = src_h[2u];
    float _e1793 = src_h[1u];
    float _e1795 = src_h[1u];
    chroma = sqrt(((_e1788 * _e1790) + (_e1793 * _e1795)));
    hue_radians_r = 5.5850534;
    float _e1799 = hue_at;
    float _e1800 = hue_radians_r;
    hue_r = cos((_e1799 + _e1800));
    hue_radians_g = 3.8397243;
    float _e1803 = hue_at;
    float _e1804 = hue_radians_g;
    hue_g = cos((_e1803 + _e1804));
    hue_radians_b = 1.7453293;
    float _e1807 = hue_at;
    float _e1808 = hue_radians_b;
    hue_b = cos((_e1807 + _e1808));
    float _e1811 = hue_r;
    float _e1812 = hue_g;
    float _e1813 = hue_b;
    float _e1815 = chroma;
    float _e1822 = _group_0_binding_0_fs.g_satr;
    float _e1824 = _group_0_binding_0_fs.g_satg;
    float _e1826 = _group_0_binding_0_fs.g_satb;
    msk_1 = dot(clamp(((vec3(_e1811, _e1812, _e1813) * _e1815) * 2.0), vec3(0.0), vec3(1.0)), -(vec3(_e1822, _e1824, _e1826)));
    vec3 _e1830 = col_2;
    vec3 _e1831 = coeff;
    vec3 _e1832 = col_2;
    float _e1835 = msk_1;
    src_h = mix(_e1830, vec3(dot(_e1831, _e1832)), vec3(_e1835));
    float _e1839 = _group_0_binding_5_fs.g_vibr;
    if ((_e1839 < 0.0)) {
        float _e1842 = src_h[0u];
        param_62 = _e1842;
        float _e1844 = src_h[1u];
        param_63 = _e1844;
        float _e1846 = src_h[2u];
        param_64 = _e1846;
        float _e1847 = SatMask_u0028_f1_u003b_f1_u003b_f1_u003b(param_62, param_63, param_64);
        float _e1851 = _group_0_binding_5_fs.g_vibr;
        local_37 = (1.0 - (abs((_e1847 - 1.0)) * abs(_e1851)));
    } else {
        float _e1856 = src_h[0u];
        param_65 = _e1856;
        float _e1858 = src_h[1u];
        param_66 = _e1858;
        float _e1860 = src_h[2u];
        param_67 = _e1860;
        float _e1861 = SatMask_u0028_f1_u003b_f1_u003b_f1_u003b(param_65, param_66, param_67);
        float _e1863 = _group_0_binding_5_fs.g_vibr;
        local_37 = (1.0 - (_e1861 * _e1863));
    }
    float _e1866 = local_37;
    sat_msk = _e1866;
    float _e1868 = _group_0_binding_5_fs.g_sat;
    sat_1 = (_e1868 + 1.0);
    float _e1870 = sat_1;
    msat = (1.0 - _e1870);
    float _e1872 = msat;
    float _e1874 = coeff[0u];
    msatx = (_e1872 * _e1874);
    float _e1876 = msat;
    float _e1878 = coeff[1u];
    msaty = (_e1876 * _e1878);
    float _e1880 = msat;
    float _e1882 = coeff[2u];
    msatz = (_e1880 * _e1882);
    float _e1884 = msatx;
    float _e1885 = sat_1;
    float _e1887 = msatx;
    float _e1888 = msaty;
    float _e1889 = msaty;
    float _e1890 = sat_1;
    float _e1892 = msaty;
    float _e1893 = msatz;
    float _e1894 = msatz;
    float _e1895 = sat_1;
    adjust = mat3x3(vec3((_e1884 + _e1885), _e1887, _e1887), vec3(_e1888, (_e1889 + _e1890), _e1892), vec3(_e1893, _e1893, (_e1894 + _e1895)));
    vec3 _e1901 = src_h;
    mat3x3 _e1902 = adjust;
    vec3 _e1903 = src_h;
    float _e1905 = sat_msk;
    src_h = mix(_e1901, (_e1902 * _e1903), vec3(clamp(_e1905, 0.0, 1.0)));
    float _e1910 = _group_0_binding_0_fs.g_CRT_br;
    float _e1912 = _group_0_binding_0_fs.g_CRT_bg;
    float _e1914 = _group_0_binding_0_fs.g_CRT_bb;
    vec3 _e1916 = src_h;
    src_h = (_e1916 * vec3(_e1910, _e1912, _e1914));
    mat3x3 _e1918 = m_ou;
    param_68 = _e1918;
    mat3x3 _e1919 = RGB_to_XYZ_mat_u0028_mf33_u003b(param_68);
    coeff = _e1919[1];
    float _e1922 = _group_0_binding_0_fs.g_GCompress;
    if ((_e1922 == 1.0)) {
        vec3 _e1924 = coeff;
        vec3 _e1925 = src_h;
        vec3 _e1927 = src_h;
        param_69 = _e1927;
        param_70 = dot(_e1924, _e1925);
        vec3 _e1928 = GamutCompression_u0028_vf3_u003b_f1_u003b(param_69, param_70);
        local_38 = clamp(_e1928, vec3(0.0), vec3(1.0));
    } else {
        vec3 _e1932 = src_h;
        local_38 = clamp(_e1932, vec3(0.0), vec3(1.0));
    }
    vec3 _e1936 = local_38;
    src_h = _e1936;
    vec3 _e1937 = src_h;
    param_71 = _e1937;
    mat3x3 _e1938 = m_ou;
    param_72 = _e1938;
    vec3 _e1939 = RGB_to_XYZ_u0028_vf3_u003b_mf33_u003b(param_71, param_72);
    param_73 = _e1939;
    vec3 _e1940 = XYZtoYxy_u0028_vf3_u003b(param_73);
    Yxy_1 = _e1940;
    float _e1942 = Yxy_1[0u];
    param_74 = _e1942;
    param_75 = 2.4;
    param_76 = 0.055;
    float _e1943 = moncurve_r_u0028_f1_u003b_f1_u003b_f1_u003b(param_74, param_75, param_76);
    toGamma = clamp(_e1943, 0.0, 1.0);
    float _e1946 = Yxy_1[0u];
    if ((_e1946 > 0.5)) {
        float _e1948 = toGamma;
        param_77 = _e1948;
        param_78 = 2.3;
        param_79 = 0.5;
        float _e1949 = contrast_sigmoid_inv_u0028_f1_u003b_f1_u003b_f1_u003b(param_77, param_78, param_79);
        local_39 = _e1949;
    } else {
        float _e1950 = toGamma;
        local_39 = _e1950;
    }
    float _e1951 = local_39;
    toGamma = _e1951;
    float _e1953 = _group_0_binding_5_fs.g_cntrst;
    if ((_e1953 > 0.0)) {
        float _e1955 = toGamma;
        param_80 = _e1955;
        float _e1957 = _group_0_binding_5_fs.g_cntrst;
        param_81 = _e1957;
        float _e1959 = _group_0_binding_5_fs.g_mid;
        param_82 = _e1959;
        float _e1960 = contrast_sigmoid_u0028_f1_u003b_f1_u003b_f1_u003b(param_80, param_81, param_82);
        local_40 = _e1960;
    } else {
        float _e1961 = toGamma;
        param_83 = _e1961;
        float _e1963 = _group_0_binding_5_fs.g_cntrst;
        param_84 = _e1963;
        float _e1965 = _group_0_binding_5_fs.g_mid;
        param_85 = _e1965;
        float _e1966 = contrast_sigmoid_inv_u0028_f1_u003b_f1_u003b_f1_u003b(param_83, param_84, param_85);
        local_40 = _e1966;
    }
    float _e1967 = local_40;
    sigmoid = _e1967;
    float _e1968 = sigmoid;
    param_86 = _e1968;
    param_87 = 2.4;
    param_88 = 0.055;
    float _e1969 = moncurve_f_u0028_f1_u003b_f1_u003b_f1_u003b(param_86, param_87, param_88);
    float _e1971 = Yxy_1[1u];
    float _e1973 = Yxy_1[2u];
    contrast_2 = vec3(_e1969, _e1971, _e1973);
    vec3 _e1975 = contrast_2;
    param_89 = _e1975;
    vec3 _e1976 = YxytoXYZ_u0028_vf3_u003b(param_89);
    param_90 = _e1976;
    mat3x3 _e1977 = m_ou;
    param_91 = _e1977;
    vec3 _e1978 = XYZ_to_RGB_u0028_vf3_u003b_mf33_u003b(param_90, param_91);
    XYZsrgb = _e1978;
    float _e1980 = _group_0_binding_5_fs.g_cntrst;
    vec3 _e1982 = src_h;
    vec3 _e1983 = XYZsrgb;
    contrast_2 = mix(_e1983, _e1982, bvec3((_e1980 == 0.0)));
    float _e1987 = _group_0_binding_5_fs.g_lum;
    vec3 _e1989 = contrast_2;
    param_92 = _e1989;
    param_93 = clamp(_e1987, -0.49, 0.99);
    vec3 _e1990 = rolled_gain_v3_u0028_vf3_u003b_f1_u003b(param_92, param_93);
    src_h = clamp(_e1990, vec3(0.0), vec3(1.0));
    float _e1995 = _group_0_binding_0_fs.post_br;
    float _e1998 = _group_0_binding_0_fs.post_br_affect_black_level;
    post_compensation_multiplier = mix((1.0 / _e1995), 1.0, (_e1998 / 100.0));
    float _e2002 = _group_0_binding_5_fs.g_space_out;
    if ((_e2002 == 0.0)) {
        float _e2005 = _group_0_binding_5_fs.g_lift;
        param_94 = (abs(_e2005) / 255.0);
        param_95 = 2.4;
        param_96 = 0.055;
        float _e2008 = moncurve_f_u0028_f1_u003b_f1_u003b_f1_u003b(param_94, param_95, param_96);
        local_41 = _e2008;
    } else {
        float _e2010 = _group_0_binding_5_fs.g_lift;
        float _e2014 = _group_0_binding_5_fs.g_space_out;
        local_41 = pow((abs(_e2010) / 255.0), ((_e2014 == 3.0) ? 2.199 : 2.4));
    }
    float _e2018 = local_41;
    float _e2020 = _group_0_binding_5_fs.g_lift;
    float _e2023 = post_compensation_multiplier;
    adjusted_lift = ((_e2018 * sign(_e2020)) * _e2023);
    float _e2025 = adjusted_lift;
    vec3 _e2026 = contrast_2;
    vec3 _e2030 = src_h;
    src_h = (_e2030 + ((vec3(1.0) - _e2026) * _e2025));
    float _e2033 = _group_0_binding_0_fs.g_Dark_to_Dim;
    DtD = ((_e2033 > 0.0) ? 1.0192641 : 1.0);
    float _e2037 = _group_0_binding_5_fs.g_space_out;
    if ((_e2037 == 3.0)) {
        vec3 _e2039 = src_h;
        local_42 = clamp(pow(_e2039, vec3(0.45470694, 0.45470694, 0.45470694)), vec3(0.0), vec3(1.0));
    } else {
        float _e2045 = _group_0_binding_5_fs.g_space_out;
        if ((_e2045 == 0.0)) {
            vec3 _e2047 = src_h;
            param_97 = _e2047;
            param_98 = 2.4;
            param_99 = 0.055;
            vec3 _e2048 = moncurve_r_f3_u0028_vf3_u003b_f1_u003b_f1_u003b(param_97, param_98, param_99);
            local_43 = _e2048;
        } else {
            vec3 _e2049 = src_h;
            float _e2050 = DtD;
            local_43 = clamp(pow(_e2049, vec3((1.0 / (2.4 * _e2050)))), vec3(0.0), vec3(1.0));
        }
        vec3 _e2058 = local_43;
        local_42 = _e2058;
    }
    vec3 _e2059 = local_42;
    TRC = _e2059;
    float _e2061 = _group_0_binding_0_fs.g_CRT_rf;
    float _e2065 = _group_0_binding_0_fs.g_CRT_sl;
    Flare = (vec3(1.1200165, 1.0, 0.31483898) * ((0.01 * (_e2061 / 5.0)) * ((0.049433 * _e2065) - 0.188367)));
    float _e2070 = post_compensation_multiplier;
    vec3 _e2071 = Flare;
    Flare = (_e2071 * _e2070);
    float _e2074 = _group_0_binding_0_fs.g_CRT_sl;
    if ((_e2074 > 0.0)) {
        vec3 _e2076 = TRC;
        vec3 _e2077 = Flare;
        local_44 = min((_e2076 + _e2077), vec3(1.0));
    } else {
        vec3 _e2081 = TRC;
        local_44 = _e2081;
    }
    vec3 _e2082 = local_44;
    TRC = _e2082;
    vec3 _e2083 = TRC;
    float _e2085 = src_rgba[3u];
    FragColor = vec4(_e2083.x, _e2083.y, _e2083.z, _e2085);
    return;
}

void main() {
    vec2 vTexCoord = _vs2fs_location0;
    vTexCoord_1 = vTexCoord;
    main_1();
    vec4 _e3 = FragColor;
    _fs2p_location0 = _e3;
    return;
}

// Baked by tools/potato-bake (lot POTATO-GL): do not edit.
