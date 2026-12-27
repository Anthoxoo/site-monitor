package com.monitor.model;
public record CheckItem(int id_url, String utc_time_checked,Integer ms_response_time,int http_code, String error){}